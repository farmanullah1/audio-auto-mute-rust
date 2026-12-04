use crate::logger;
use std::ptr;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::{
    IAudioSessionControl2, IAudioSessionEnumerator, IAudioSessionManager2, IMMDeviceEnumerator,
    ISimpleAudioVolume, eConsole, eRender,
};
use windows::Win32::System::Com::CLSCTX_ALL;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32, Process32First, Process32Next, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::core::{GUID, Interface, Result};

/// Get the process name for a given PID using ToolHelp32 snapshot
fn get_process_name(pid: u32) -> Option<String> {
    unsafe {
        match CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            Ok(snapshot) => {
                let mut entry: PROCESSENTRY32 = std::mem::zeroed();
                entry.dwSize = std::mem::size_of::<PROCESSENTRY32>() as u32;

                if Process32First(snapshot, &mut entry).is_ok() {
                    loop {
                        if entry.th32ProcessID == pid {
                            let name = entry
                                .szExeFile
                                .iter()
                                .take_while(|&&c| c != 0)
                                .map(|&c| c as u8 as char)
                                .collect::<String>();
                            let _ = CloseHandle(snapshot);
                            return Some(name);
                        }
                        if Process32Next(snapshot, &mut entry).is_err() {
                            break;
                        }
                    }
                }

                let _ = CloseHandle(snapshot);
                None
            }
            Err(_) => None,
        }
    }
}

/// Get the current process name
pub fn current_process_name() -> String {
    let pid = unsafe { GetCurrentProcessId() };
    get_process_name(pid).unwrap_or_else(|| "unknown".to_string())
}

/// Mute or unmute a specific audio session by process name
pub fn mute_session_by_process(
    enumerator: &IMMDeviceEnumerator,
    process_name: &str,
    mute: bool,
) -> Result<()> {
    let process_name_lower = process_name.to_lowercase();

    // Activate IAudioSessionManager2 from the default audio endpoint
    let device = unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eConsole)? };

    let session_manager2: IAudioSessionManager2 =
        unsafe { device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)? };

    // Get the session enumerator
    let session_enum: IAudioSessionEnumerator = unsafe { session_manager2.GetSessionEnumerator()? };

    let count = unsafe { session_enum.GetCount()? };

    let mut muted_any = false;

    for i in 0..count {
        let session_control = match unsafe { session_enum.GetSession(i) } {
            Ok(sc) => sc,
            Err(_) => continue,
        };

        // Try to cast to IAudioSessionControl2 to get process ID
        let session_control2: IAudioSessionControl2 = match session_control.cast() {
            Ok(sc2) => sc2,
            Err(_) => continue,
        };

        let pid = match unsafe { session_control2.GetProcessId() } {
            Ok(p) => p,
            Err(_) => continue,
        };

        let proc_name = match get_process_name(pid) {
            Some(n) => n,
            None => continue,
        };

        if proc_name.to_lowercase() != process_name_lower {
            continue;
        }

        // Get session identifier for ISimpleAudioVolume lookup
        let session_id: windows::core::PWSTR =
            match unsafe { session_control2.GetSessionIdentifier() } {
                Ok(sid) => sid,
                Err(_) => continue,
            };

        // Get ISimpleAudioVolume for this session
        let simple_volume: ISimpleAudioVolume = match unsafe {
            session_manager2.GetSimpleAudioVolume(
                Some(session_id.0 as *const GUID),
                0, // stream flags
            )
        } {
            Ok(sv) => sv,
            Err(_) => continue,
        };

        let _ = unsafe { simple_volume.SetMute(mute, ptr::null()) };

        muted_any = true;
        logger::info(&format!(
            "App-specific mute: {} process '{}' (PID {})",
            if mute { "muting" } else { "unmuting" },
            proc_name,
            pid
        ));
    }

    if muted_any {
        Ok(())
    } else {
        Err(windows::core::Error::from_win32())
    }
}

/// Mute all processes in the given list
pub fn mute_processes(
    enumerator: &IMMDeviceEnumerator,
    process_names: &[String],
    mute: bool,
) -> Result<()> {
    if process_names.is_empty() {
        return Ok(());
    }

    let mut errors = Vec::new();
    for proc_name in process_names {
        match mute_session_by_process(enumerator, proc_name, mute) {
            Ok(_) => {}
            Err(e) => errors.push((proc_name.clone(), e)),
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(windows::core::Error::from_win32())
    }
}

/// Check if any matching audio sessions are currently muted
pub fn are_processes_muted(
    enumerator: &IMMDeviceEnumerator,
    process_names: &[String],
) -> Result<bool> {
    if process_names.is_empty() {
        return Ok(false);
    }

    let device = unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eConsole)? };

    let session_manager2: IAudioSessionManager2 =
        unsafe { device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)? };

    let session_enum: IAudioSessionEnumerator = unsafe { session_manager2.GetSessionEnumerator()? };

    let count = unsafe { session_enum.GetCount()? };

    for i in 0..count {
        let session_control = match unsafe { session_enum.GetSession(i) } {
            Ok(sc) => sc,
            Err(_) => continue,
        };

        let session_control2: IAudioSessionControl2 = match session_control.cast() {
            Ok(sc2) => sc2,
            Err(_) => continue,
        };

        let pid = match unsafe { session_control2.GetProcessId() } {
            Ok(p) => p,
            Err(_) => continue,
        };

        let proc_name = match get_process_name(pid) {
            Some(n) => n,
            None => continue,
        };

        if !process_names
            .iter()
            .any(|p| p.to_lowercase() == proc_name.to_lowercase())
        {
            continue;
        }

        let session_id: windows::core::PWSTR =
            match unsafe { session_control2.GetSessionIdentifier() } {
                Ok(sid) => sid,
                Err(_) => continue,
            };

        let simple_volume: ISimpleAudioVolume = match unsafe {
            session_manager2.GetSimpleAudioVolume(Some(session_id.0 as *const GUID), 0)
        } {
            Ok(sv) => sv,
            Err(_) => continue,
        };

        let is_muted = match unsafe { simple_volume.GetMute() } {
            Ok(m) => m.as_bool(),
            Err(_) => false,
        };

        if is_muted {
            return Ok(true);
        }
    }

    Ok(false)
}

#[derive(Debug, Clone)]
pub struct AudioSessionInfo {
    pub pid: u32,
    pub process_name: String,
    pub is_muted: bool,
    pub volume: f32,
}

/// Enumerate active audio sessions on the default render endpoint.
pub fn list_audio_sessions(enumerator: &IMMDeviceEnumerator) -> Result<Vec<AudioSessionInfo>> {
    let device = unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eConsole)? };
    let session_manager2: IAudioSessionManager2 =
        unsafe { device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)? };
    let session_enum: IAudioSessionEnumerator = unsafe { session_manager2.GetSessionEnumerator()? };
    let count = unsafe { session_enum.GetCount()? };

    let mut sessions = Vec::new();
    for i in 0..count {
        let Ok(session_control) = (unsafe { session_enum.GetSession(i) }) else {
            continue;
        };
        let Ok(session_control2) = session_control.cast::<IAudioSessionControl2>() else {
            continue;
        };
        let Ok(pid) = (unsafe { session_control2.GetProcessId() }) else {
            continue;
        };
        if pid == 0 {
            continue;
        }
        let Some(process_name) = get_process_name(pid) else {
            continue;
        };
        let Ok(session_id) = (unsafe { session_control2.GetSessionIdentifier() }) else {
            continue;
        };
        let Ok(simple_volume) = (unsafe {
            session_manager2.GetSimpleAudioVolume(Some(session_id.0 as *const GUID), 0)
        }) else {
            continue;
        };
        let is_muted = unsafe { simple_volume.GetMute() }
            .map(|m| m.as_bool())
            .unwrap_or(false);
        let volume = unsafe { simple_volume.GetMasterVolume() }.unwrap_or(1.0);

        sessions.push(AudioSessionInfo {
            pid,
            process_name,
            is_muted,
            volume,
        });
    }

    Ok(sessions)
}
