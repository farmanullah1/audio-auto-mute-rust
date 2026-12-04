use crate::config::Config;
use std::ptr;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::{
    DEVICE_STATE, Endpoints::IAudioEndpointVolume, IMMDevice, IMMDeviceEnumerator,
    MMDeviceEnumerator, eConsole, eRender,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantClear;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::core::{GUID, PWSTR, Result};

const DEVICE_STATE_ACTIVE: u32 = 1;
const DEVICE_STATE_UNPLUGGED: u32 = 8;

// Real volume handle wrapping IAudioEndpointVolume COM interface
use crate::audio::mute::VolumeControl;

#[derive(Clone, Debug)]
pub struct AudioVolumeHandle {
    pub device_id: String,
    pub volume: Option<IAudioEndpointVolume>,
}

#[allow(non_snake_case)]
impl AudioVolumeHandle {
    pub fn GetMute(&self) -> Result<bool> {
        match &self.volume {
            Some(v) => unsafe { v.GetMute().map(|b| b.as_bool()) },
            None => Ok(false),
        }
    }

    pub fn SetMute(&self, mute: bool) -> Result<()> {
        match &self.volume {
            Some(v) => unsafe { v.SetMute(mute, ptr::null()) },
            None => Ok(()),
        }
    }

    pub fn GetMasterVolumeLevelScalar(&self) -> Result<f32> {
        match &self.volume {
            Some(v) => unsafe { v.GetMasterVolumeLevelScalar() },
            None => Ok(0.5),
        }
    }

    pub fn SetMasterVolumeLevelScalar(&self, vol: f32) -> Result<()> {
        match &self.volume {
            Some(v) => unsafe { v.SetMasterVolumeLevelScalar(vol, ptr::null()) },
            None => Ok(()),
        }
    }
}

impl VolumeControl for AudioVolumeHandle {
    fn device_id(&self) -> &str {
        &self.device_id
    }
    fn get_mute(&self) -> Result<bool> {
        self.GetMute()
    }
    fn set_mute(&self, mute: bool) -> Result<()> {
        self.SetMute(mute)
    }
    fn get_scalar(&self) -> Result<f32> {
        self.GetMasterVolumeLevelScalar()
    }
    fn set_scalar(&self, vol: f32) -> Result<()> {
        self.SetMasterVolumeLevelScalar(vol)
    }
}

pub fn pwstr_to_string(pwstr: PWSTR) -> Option<String> {
    if pwstr.0.is_null() {
        return None;
    }
    unsafe {
        let mut len: usize = 0;
        while *pwstr.0.add(len) != 0 {
            len += 1;
        }
        if len == 0 {
            CoTaskMemFree(Some(pwstr.0 as *mut _));
            return Some(String::new());
        }
        let slice: &[u16] = std::slice::from_raw_parts(pwstr.0, len);
        let result = String::from_utf16(slice).ok();
        CoTaskMemFree(Some(pwstr.0 as *mut _));
        result
    }
}

fn wide_to_pwstr(s: &str) -> PWSTR {
    let v: Vec<u16> = s.encode_utf16().collect();
    PWSTR(v.as_ptr() as *mut u16)
}

pub fn get_device_enumerator() -> Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

pub fn get_endpoint_volume(
    enumerator: &IMMDeviceEnumerator,
    device_id: &str,
) -> Option<AudioVolumeHandle> {
    let pwstr = wide_to_pwstr(device_id);
    let device = match unsafe { enumerator.GetDevice(pwstr) } {
        Ok(d) => d,
        Err(_) => return None,
    };

    let volume = unsafe { device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) }.ok();

    Some(AudioVolumeHandle {
        device_id: device_id.to_string(),
        volume,
    })
}

pub fn get_friendly_name(_enumerator: &IMMDeviceEnumerator, device_id: &str) -> String {
    if device_id.is_empty() {
        return "Unknown Device".to_string();
    }
    device_id.to_string()
}

/// A hardware-independent trait for audio endpoint operations used in tests.
pub struct RealEndpointProvider;

impl EndpointProvider for RealEndpointProvider {
    fn default_render_device(&self, enumerator: &IMMDeviceEnumerator) -> Option<(String, String)> {
        let (id, name) = get_default_render_device(enumerator);
        match (id, name) {
            (Some(id), Some(name)) => Some((id, name)),
            _ => None,
        }
    }

    fn device_active(&self, enumerator: &IMMDeviceEnumerator, device_id: &str) -> bool {
        is_device_active(enumerator, device_id)
    }

    fn endpoint_volume(
        &self,
        enumerator: &IMMDeviceEnumerator,
        device_id: &str,
    ) -> Option<AudioVolumeHandle> {
        get_endpoint_volume(enumerator, device_id)
    }

    fn enumerate_playback_endpoints(&self, enumerator: &IMMDeviceEnumerator) -> Vec<String> {
        let collection = match unsafe {
            enumerator.EnumAudioEndpoints(
                eRender,
                windows::Win32::Media::Audio::DEVICE_STATE(0x0000000F),
            )
        } {
            Ok(c) => c,
            Err(_) => return Vec::new(),
        };
        let count = match unsafe { collection.GetCount() } {
            Ok(c) => c as usize,
            Err(_) => return Vec::new(),
        };
        let mut ids = Vec::new();
        for idx in 0..count {
            if let Ok(imm) = unsafe { collection.Item(idx as u32) }
                && let Ok(id_pwstr) = unsafe { imm.GetId() }
                && let Some(id) = pwstr_to_string(id_pwstr)
                && !id.is_empty()
            {
                ids.push(id);
            }
        }
        ids
    }

    fn set_default_render_device(
        &mut self,
        _enumerator: &IMMDeviceEnumerator,
        _device_id: &str,
    ) -> windows::core::Result<()> {
        Err(windows::core::Error::from_win32())
    }
}

pub fn get_device_state(enumerator: &IMMDeviceEnumerator, device_id: &str) -> Option<u32> {
    let pwstr = wide_to_pwstr(device_id);
    match unsafe { enumerator.GetDevice(pwstr) } {
        Ok(device) => match unsafe { device.GetState() } {
            Ok(state) => Some(state.0),
            Err(_) => None,
        },
        Err(_) => None,
    }
}

pub fn is_device_active(enumerator: &IMMDeviceEnumerator, device_id: &str) -> bool {
    match get_device_state(enumerator, device_id) {
        Some(state) => state == DEVICE_STATE_ACTIVE,
        None => false,
    }
}

pub fn get_default_render_device(
    enumerator: &IMMDeviceEnumerator,
) -> (Option<String>, Option<String>) {
    match unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eConsole) } {
        Ok(device) => {
            let id = match unsafe { device.GetId() } {
                Ok(id) => pwstr_to_string(id),
                Err(_) => None,
            };
            let name = id
                .clone()
                .or_else(|| Some("Default Playback Device".to_string()));
            (id, name)
        }
        Err(_) => (None, None),
    }
}

pub fn discover_tracked_earphone(
    enumerator: &IMMDeviceEnumerator,
    target_name: Option<&str>,
    target_id: Option<&str>,
) -> (Option<String>, Option<String>) {
    let collection = match unsafe {
        enumerator.EnumAudioEndpoints(
            eRender,
            windows::Win32::Media::Audio::DEVICE_STATE(0x0000000F),
        )
    } {
        Ok(c) => c,
        Err(_) => return (None, None),
    };
    let count = match unsafe { collection.GetCount() } {
        Ok(c) => c as usize,
        Err(_) => return (None, None),
    };

    let mut candidates: Vec<(String, String, u32)> = Vec::new();
    for i in 0..count {
        match unsafe { collection.Item(i as u32) } {
            Ok(imm) => {
                let id = match unsafe { imm.GetId() } {
                    Ok(id) => pwstr_to_string(id).unwrap_or_default(),
                    Err(_) => continue,
                };
                let name = id.clone();
                let state = match unsafe { imm.GetState() } {
                    Ok(s) => s.0,
                    Err(_) => continue,
                };
                candidates.push((id, name, state));
            }
            Err(_) => continue,
        }
    }

    // 1. Match by exact ID
    if let Some(target_id) = target_id {
        for (dev_id, name, _) in &candidates {
            if dev_id.trim() == target_id.trim() {
                return (Some(dev_id.clone()), Some(name.clone()));
            }
        }
    }

    // 2. Match by name
    if let Some(target_name) = target_name {
        let target_lower = target_name.to_lowercase();
        for (dev_id, name, state) in &candidates {
            if *state == DEVICE_STATE_ACTIVE && name.to_lowercase().contains(&target_lower) {
                return (Some(dev_id.clone()), Some(name.clone()));
            }
        }
        for (dev_id, name, _) in &candidates {
            if name.to_lowercase().contains(&target_lower) {
                return (Some(dev_id.clone()), Some(name.clone()));
            }
        }
    }

    // 3. Auto-detect from default device
    if let (Some(def_id), Some(def_name)) = get_default_render_device(enumerator) {
        let name_lower = def_name.to_lowercase();
        if Config::earphone_keywords()
            .iter()
            .any(|kw| name_lower.contains(kw))
        {
            return (Some(def_id), Some(def_name));
        }
    }

    // 4. Auto-detect from earphone keywords
    let generic_chips = ["realtek", "high definition audio", "intel(r)", "amd "];

    for (dev_id, name, state) in &candidates {
        if *state == DEVICE_STATE_ACTIVE {
            let name_lower = name.to_lowercase();
            if Config::earphone_keywords()
                .iter()
                .any(|kw| name_lower.contains(kw))
                && !generic_chips.iter().any(|chip| name_lower.contains(chip))
            {
                return (Some(dev_id.clone()), Some(name.clone()));
            }
        }
    }

    for (dev_id, name, state) in &candidates {
        if *state == DEVICE_STATE_UNPLUGGED {
            let name_lower = name.to_lowercase();
            if Config::earphone_keywords()
                .iter()
                .any(|kw| name_lower.contains(kw))
                && !generic_chips.iter().any(|chip| name_lower.contains(chip))
            {
                return (Some(dev_id.clone()), Some(name.clone()));
            }
        }
    }

    for (dev_id, name, state) in &candidates {
        if *state == DEVICE_STATE_ACTIVE {
            let name_lower = name.to_lowercase();
            if Config::earphone_keywords()
                .iter()
                .any(|kw| name_lower.contains(kw))
            {
                return (Some(dev_id.clone()), Some(name.clone()));
            }
        }
    }

    for (dev_id, name, _) in &candidates {
        let name_lower = name.to_lowercase();
        if Config::earphone_keywords()
            .iter()
            .any(|kw| name_lower.contains(kw))
        {
            return (Some(dev_id.clone()), Some(name.clone()));
        }
    }

    (None, None)
}

/// A hardware-independent provider for audio endpoint operations.
/// Tests use a fake impl so core mute/restore and state transitions can be
/// verified without real Windows COM devices.
pub trait EndpointProvider {
    fn default_render_device(&self, enumerator: &IMMDeviceEnumerator) -> Option<(String, String)>;
    fn device_active(&self, enumerator: &IMMDeviceEnumerator, device_id: &str) -> bool;
    fn endpoint_volume(
        &self,
        enumerator: &IMMDeviceEnumerator,
        device_id: &str,
    ) -> Option<AudioVolumeHandle>;
    fn enumerate_playback_endpoints(&self, enumerator: &IMMDeviceEnumerator) -> Vec<String>;
    fn set_default_render_device(
        &mut self,
        enumerator: &IMMDeviceEnumerator,
        device_id: &str,
    ) -> windows::core::Result<()>;
}

#[derive(Debug, Clone)]
pub struct RenderDeviceInfo {
    pub id: String,
    pub name: String,
    pub state: u32,
    pub is_active: bool,
    pub is_default: bool,
    pub is_earphone_candidate: bool,
}

fn read_device_friendly_name(device: &IMMDevice) -> Option<String> {
    const PKEY_FRIENDLY_NAME: PROPERTYKEY = PROPERTYKEY {
        fmtid: GUID::from_values(
            0xa45c254e,
            0xdf1c,
            0x4efd,
            [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0],
        ),
        pid: 14,
    };
    let store: IPropertyStore = unsafe { device.OpenPropertyStore(STGM_READ) }.ok()?;
    let mut prop = unsafe { store.GetValue(&PKEY_FRIENDLY_NAME) }.ok()?;
    let name = unsafe {
        let pwsz = prop.Anonymous.Anonymous.Anonymous.pwszVal;
        if !pwsz.is_null() {
            pwsz.to_string().ok()
        } else {
            None
        }
    };
    unsafe {
        let _ = PropVariantClear(&mut prop);
    }
    name
}

pub fn list_render_devices(enumerator: &IMMDeviceEnumerator) -> Vec<RenderDeviceInfo> {
    let (default_id, _) = get_default_render_device(enumerator);
    let collection =
        match unsafe { enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE(0x0000000F)) } {
            Ok(c) => c,
            Err(_) => return Vec::new(),
        };
    let count = match unsafe { collection.GetCount() } {
        Ok(c) => c as usize,
        Err(_) => return Vec::new(),
    };

    let mut devices = Vec::with_capacity(count);
    for i in 0..count {
        let Ok(imm) = (unsafe { collection.Item(i as u32) }) else {
            continue;
        };
        let Ok(id_pwstr) = (unsafe { imm.GetId() }) else {
            continue;
        };
        let Some(id) = pwstr_to_string(id_pwstr) else {
            continue;
        };
        let state = unsafe { imm.GetState() }.map(|s| s.0).unwrap_or(0);
        let name = read_device_friendly_name(&imm).unwrap_or_else(|| id.clone());
        let name_lower = name.to_lowercase();
        let is_earphone_candidate = Config::earphone_keywords()
            .iter()
            .any(|kw| name_lower.contains(kw));
        devices.push(RenderDeviceInfo {
            is_default: default_id.as_deref() == Some(&id),
            is_active: state == DEVICE_STATE_ACTIVE,
            id,
            name,
            state,
            is_earphone_candidate,
        });
    }
    devices
}

pub fn print_devices_summary(enumerator: &IMMDeviceEnumerator) {
    let collection = match unsafe {
        enumerator.EnumAudioEndpoints(
            eRender,
            windows::Win32::Media::Audio::DEVICE_STATE(0x0000000F),
        )
    } {
        Ok(c) => c,
        Err(_) => return,
    };
    let count = match unsafe { collection.GetCount() } {
        Ok(c) => c as usize,
        Err(_) => return,
    };

    println!("\n{}", "=".repeat(50));
    println!(" Audio Playback Endpoints");
    println!("{}", "=".repeat(50));

    for i in 0..count {
        match unsafe { collection.Item(i as u32) } {
            Ok(imm) => {
                let id = match unsafe { imm.GetId() } {
                    Ok(id) => pwstr_to_string(id).unwrap_or_default(),
                    Err(_) => continue,
                };
                let state = match unsafe { imm.GetState() } {
                    Ok(s) => match s.0 {
                        1 => "Active",
                        2 => "Disabled",
                        4 => "Not Present",
                        8 => "Unplugged",
                        _ => "Unknown",
                    },
                    Err(_) => "Unknown",
                };
                println!("{}: {} (State: {})", i, id, state);
            }
            Err(_) => continue,
        }
    }

    println!("{}", "=".repeat(50));
    println!();
}
