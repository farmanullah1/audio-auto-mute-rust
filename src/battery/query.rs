#![allow(non_camel_case_types)]

use crate::EarphoneBatteryInfo;
use crate::config::Config;
use std::ptr;
use std::time::Instant;

unsafe extern "system" {
    fn LoadLibraryA(lpLibFileName: *const u8) -> *mut std::ffi::c_void;
    fn GetProcAddress(
        hModule: *mut std::ffi::c_void,
        lpProcName: *const u8,
    ) -> *mut std::ffi::c_void;
    fn FreeLibrary(hModule: *mut std::ffi::c_void) -> i32;
}

#[allow(non_camel_case_types)]
type CM_Get_Device_ID_List_SizeW =
    unsafe extern "system" fn(*mut u32, *mut std::ffi::c_void, u32) -> u32;
type CM_Get_Device_ID_ListW =
    unsafe extern "system" fn(*mut std::ffi::c_void, *mut u16, u32, u32) -> u32;
type CM_Locate_DevNodeW = unsafe extern "system" fn(*mut u32, *const u16, u32) -> u32;
type CM_Get_DevNode_PropertyW = unsafe extern "system" fn(
    u32,
    *const std::ffi::c_void,
    *mut u32,
    *mut std::ffi::c_void,
    *mut u32,
    u32,
) -> u32;

const CR_SUCCESS: u32 = 0;

const PKEY_BATTERY_PERCENT_FMTID: windows::core::GUID = windows::core::GUID::from_values(
    0x104EA319,
    0x6EE2,
    0x4701,
    [0xBD, 0x47, 0x8D, 0xDB, 0xF4, 0x25, 0xBB, 0xE5],
);
const PKEY_BATTERY_PERCENT_PID: u32 = 2;

const PKEY_BATTERY_STATUS_FMTID: windows::core::GUID = windows::core::GUID::from_values(
    0x104EA319,
    0x6EE2,
    0x4701,
    [0xBD, 0x47, 0x8D, 0xDB, 0xF4, 0x25, 0xBB, 0xE5],
);
const PKEY_BATTERY_STATUS_PID: u32 = 3;

const PKEY_NAME_FMTID: windows::core::GUID = windows::core::GUID::from_values(
    0xB725F130,
    0x47EF,
    0x101A,
    [0xA5, 0xF1, 0x02, 0x60, 0x8C, 0x9E, 0xEB, 0xAC],
);
const PKEY_NAME_PID: u32 = 10;

const PKEY_FRIENDLY_NAME_FMTID: windows::core::GUID = windows::core::GUID::from_values(
    0xA45C254E,
    0xDF1C,
    0x4EFD,
    [0x80, 0x20, 0x67, 0xD1, 0x46, 0xA8, 0x50, 0xE0],
);
const PKEY_FRIENDLY_NAME_PID: u32 = 14;

fn get_proc_address(module: *mut std::ffi::c_void, name: &str) -> Option<*mut std::ffi::c_void> {
    match std::ffi::CString::new(name) {
        Ok(c_name) => unsafe { Some(GetProcAddress(module, c_name.as_ptr() as *const u8)) },
        Err(_) => None,
    }
}

fn get_device_id_list_size(module: *mut std::ffi::c_void) -> Option<u32> {
    let f = {
        let p = get_proc_address(module, "CM_Get_Device_ID_List_SizeW")?;
        unsafe { std::mem::transmute::<*mut std::ffi::c_void, CM_Get_Device_ID_List_SizeW>(p) }
    };
    let mut buf_len: u32 = 0;
    let res = unsafe { f(&mut buf_len, ptr::null_mut(), 0) };
    if res != CR_SUCCESS || buf_len <= 1 {
        return None;
    }
    Some(buf_len)
}

fn get_device_id_list(module: *mut std::ffi::c_void, buf_len: u32) -> Option<Vec<u16>> {
    let f = {
        let p = get_proc_address(module, "CM_Get_Device_ID_ListW")?;
        unsafe { std::mem::transmute::<*mut std::ffi::c_void, CM_Get_Device_ID_ListW>(p) }
    };
    let mut buf: Vec<u16> = vec![0; buf_len as usize];
    let res = unsafe { f(ptr::null_mut(), buf.as_mut_ptr(), buf_len, 0) };
    if res != CR_SUCCESS {
        return None;
    }
    Some(buf)
}

fn locate_dev_node(module: *mut std::ffi::c_void, device_id: &[u16]) -> Option<u32> {
    let f = {
        let p = get_proc_address(module, "CM_Locate_DevNodeW")?;
        unsafe { std::mem::transmute::<*mut std::ffi::c_void, CM_Locate_DevNodeW>(p) }
    };
    let mut dn: u32 = 0;
    let res = unsafe { f(&mut dn, device_id.as_ptr(), 0) };
    if res != CR_SUCCESS {
        return None;
    }
    Some(dn)
}

fn get_dev_node_property(
    module: *mut std::ffi::c_void,
    dev_inst: u32,
    fmtid: &windows::core::GUID,
    pid: u32,
    buf: &mut [u8],
    buf_size: &mut u32,
) -> u32 {
    let f = match get_proc_address(module, "CM_Get_DevNode_PropertyW") {
        Some(p) => unsafe {
            std::mem::transmute::<*mut std::ffi::c_void, CM_Get_DevNode_PropertyW>(p)
        },
        None => return CR_SUCCESS,
    };
    let guid_bytes = unsafe { std::mem::transmute::<windows::core::GUID, [u8; 16]>(*fmtid) };
    let mut prop_key = [0u8; 20];
    prop_key[0..16].copy_from_slice(&guid_bytes);
    prop_key[16..20].copy_from_slice(&pid.to_le_bytes());
    unsafe {
        f(
            dev_inst,
            prop_key.as_ptr() as *const std::ffi::c_void,
            ptr::null_mut(),
            buf.as_mut_ptr() as *mut std::ffi::c_void,
            buf_size,
            0,
        )
    }
}

fn get_property_string(
    module: *mut std::ffi::c_void,
    dev_inst: u32,
    fmtid: &windows::core::GUID,
    pid: u32,
) -> Option<String> {
    let mut buf = [0u16; 512];
    let mut buf_size: u32 = 1024;
    let res = get_dev_node_property(
        module,
        dev_inst,
        fmtid,
        pid,
        unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut u8, 1024) },
        &mut buf_size,
    );
    if res != CR_SUCCESS {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16(&buf[..len]).ok()
}

fn get_property_byte(
    module: *mut std::ffi::c_void,
    dev_inst: u32,
    fmtid: &windows::core::GUID,
    pid: u32,
) -> Option<u8> {
    let mut buf = [0u8; 4];
    let mut buf_size: u32 = 4;
    let res = get_dev_node_property(module, dev_inst, fmtid, pid, &mut buf, &mut buf_size);
    if res != CR_SUCCESS || buf_size < 1 {
        return None;
    }
    Some(buf[0])
}

fn clean_target_keyword(kw: &str) -> String {
    let kw = kw.trim();
    if let (Some(start), Some(end)) = (kw.find('('), kw.rfind(')'))
        && end > start
    {
        return kw[start + 1..end].trim().to_string();
    }
    kw.to_string()
}

fn is_earphone_device(dev_name_lower: &str, did_lower: &str, target_keywords: &[&str]) -> bool {
    if target_keywords.is_empty() {
        return Config::earphone_keywords()
            .iter()
            .any(|kw| dev_name_lower.contains(kw));
    }
    for kw in target_keywords {
        let clean_kw = clean_target_keyword(kw);
        if clean_kw.is_empty() {
            continue;
        }
        if dev_name_lower.contains(&clean_kw)
            || did_lower.contains(&clean_kw)
            || dev_name_lower.contains(kw)
        {
            return true;
        }
    }
    false
}

pub fn query_bluetooth_battery(
    target_names: Option<&[String]>,
) -> Result<EarphoneBatteryInfo, Box<dyn std::error::Error>> {
    let module = unsafe { LoadLibraryA("cfgmgr32.dll\0".as_bytes().as_ptr()) };
    if module.is_null() {
        return Ok(EarphoneBatteryInfo::default());
    }

    let mut info = EarphoneBatteryInfo::default();

    let target_keywords: Vec<&str> = match target_names {
        Some(names) => names
            .iter()
            .filter(|n| !n.is_empty())
            .map(|n| n.as_str())
            .collect(),
        None => Vec::new(),
    };

    let buf_len = match get_device_id_list_size(module) {
        Some(l) => l,
        None => {
            unsafe {
                FreeLibrary(module);
            }
            return Ok(info);
        }
    };

    let buf = match get_device_id_list(module, buf_len) {
        Some(b) => b,
        None => {
            unsafe {
                FreeLibrary(module);
            }
            return Ok(info);
        }
    };

    let mut dev_ids: Vec<&[u16]> = Vec::new();
    let mut start = 0;
    for (i, &c) in buf.iter().enumerate() {
        if c == 0 {
            if i > start {
                dev_ids.push(&buf[start..i]);
            }
            start = i + 1;
        }
    }

    for did in dev_ids {
        let did_str = String::from_utf16_lossy(did);
        let did_lower = did_str.to_lowercase();

        if !did_lower.starts_with("bthenum\\")
            && !did_lower.starts_with("bthle\\")
            && !did_lower.starts_with("bth\\")
        {
            continue;
        }

        let dev_inst = match locate_dev_node(module, did) {
            Some(d) => d,
            None => continue,
        };

        let dev_name = get_property_string(module, dev_inst, &PKEY_NAME_FMTID, PKEY_NAME_PID)
            .or_else(|| {
                get_property_string(
                    module,
                    dev_inst,
                    &PKEY_FRIENDLY_NAME_FMTID,
                    PKEY_FRIENDLY_NAME_PID,
                )
            })
            .unwrap_or_default();

        let dev_name_lower = dev_name.to_lowercase();

        if !is_earphone_device(&dev_name_lower, &did_lower, &target_keywords) {
            continue;
        }

        info.device_name = if dev_name.is_empty() {
            "Bluetooth Earphone".to_string()
        } else {
            dev_name
        };

        let batt_val = match get_property_byte(
            module,
            dev_inst,
            &PKEY_BATTERY_PERCENT_FMTID,
            PKEY_BATTERY_PERCENT_PID,
        ) {
            Some(v) if v <= 100 => v as u32,
            _ => continue,
        };

        info.last_updated = Some(Instant::now());

        let charging_val = get_property_byte(
            module,
            dev_inst,
            &PKEY_BATTERY_STATUS_FMTID,
            PKEY_BATTERY_STATUS_PID,
        )
        .and_then(|v| match v {
            3 => Some(true),
            1 | 2 => Some(false),
            _ => None,
        });

        if dev_name_lower.contains("left")
            || did_lower.contains("left")
            || did_lower.contains("(l)")
            || did_lower.contains("- l")
            || did_lower.contains("_l_")
        {
            info.left = Some(batt_val);
            info.charging_left = charging_val;
        } else if dev_name_lower.contains("right")
            || did_lower.contains("right")
            || did_lower.contains("(r)")
            || did_lower.contains("- r")
            || did_lower.contains("_r_")
        {
            info.right = Some(batt_val);
            info.charging_right = charging_val;
        } else if dev_name_lower.contains("case")
            || dev_name_lower.contains("charging case")
            || did_lower.contains("(c)")
            || did_lower.contains("_case_")
        {
            info.case = Some(batt_val);
            info.charging_case = charging_val;
        } else {
            info.overall = Some(batt_val);
            info.charging_overall = charging_val;
        }
    }

    unsafe {
        FreeLibrary(module);
    }
    Ok(info)
}
