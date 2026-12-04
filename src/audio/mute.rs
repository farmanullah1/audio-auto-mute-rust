use crate::audio::devices::{get_device_enumerator, get_endpoint_volume};
use crate::config::SavedDeviceState;
use crate::logger;
use std::collections::HashMap;
use std::time::Instant;

pub fn mute_endpoint(
    device_id: &str,
    device_name: &str,
    saved_states: &mut HashMap<String, SavedDeviceState>,
    safe_volume_cap: Option<u32>,
) -> bool {
    let enumerator = match get_device_enumerator() {
        Ok(e) => e,
        Err(_) => {
            logger::warn("Could not create device enumerator");
            return false;
        }
    };

    let volume = match get_endpoint_volume(&enumerator, device_id) {
        Some(v) => v,
        None => {
            logger::warn(&format!(
                "Could not acquire volume interface for: {}",
                device_name
            ));
            return false;
        }
    };

    let current_mute = volume.GetMute().unwrap_or_default();

    let current_vol = volume.GetMasterVolumeLevelScalar().unwrap_or(0.0);

    if current_mute {
        logger::info(&format!(
            "Device '{}' is already muted. Preserving original mute state.",
            device_name
        ));
        saved_states.insert(
            device_id.to_string(),
            SavedDeviceState {
                name: device_name.to_string(),
                previous_mute: true,
                previous_vol: current_vol,
                script_muted: false,
                volume_reduced: false,
                state_changed_at: Some(Instant::now()),
            },
        );
        return true;
    }

    saved_states.insert(
        device_id.to_string(),
        SavedDeviceState {
            name: device_name.to_string(),
            previous_mute: false,
            previous_vol: current_vol,
            script_muted: true,
            volume_reduced: false,
            state_changed_at: Some(Instant::now()),
        },
    );

    match volume.SetMute(true) {
        Ok(_) => {}
        Err(e) => {
            logger::error(&format!("Failed to mute device '{}': {}", device_name, e));
            return false;
        }
    }

    let vol_pct = (current_vol * 100.0).round() as i32;
    logger::warn(&format!(
        "*** [ACTION] Muted playback device: '{}' (Volume was: {}%%) ***",
        device_name, vol_pct
    ));

    if let Some(cap) = safe_volume_cap {
        let safe_scalar = (cap as f32).clamp(0.0, 100.0) / 100.0;
        if current_vol > safe_scalar {
            match volume.SetMasterVolumeLevelScalar(safe_scalar) {
                Ok(_) => {
                    if let Some(state) = saved_states.get_mut(device_id) {
                        state.volume_reduced = true;
                    }
                    logger::info(&format!(
                        "Capped volume slider of '{}' from {}% to safe level {}%.",
                        device_name, vol_pct, cap
                    ));
                }
                Err(e) => logger::debug(&format!("Could not cap volume scalar: {}", e)),
            }
        }
    }

    true
}

pub fn restore_endpoint(
    device_id: &str,
    saved_states: &mut HashMap<String, SavedDeviceState>,
) -> bool {
    let state_info = match saved_states.get(device_id) {
        Some(s) => s.clone(),
        None => return false,
    };

    if !state_info.script_muted {
        logger::info(&format!(
            "Device '{}' was already muted prior to script action; leaving muted.",
            state_info.name
        ));
        return false;
    }

    let enumerator = match get_device_enumerator() {
        Ok(e) => e,
        Err(_) => return false,
    };

    let volume = match get_endpoint_volume(&enumerator, device_id) {
        Some(v) => v,
        None => return false,
    };

    // Protect manual user changes: if user manually muted after the app muted,
    // don't override their choice
    if state_info.script_muted {
        let current_mute = volume.GetMute().unwrap_or(false);
        if current_mute {
            logger::info(&format!(
                "Device '{}' was manually muted after auto-mute; respecting user choice.",
                state_info.name
            ));
            if let Some(state) = saved_states.get_mut(device_id) {
                state.script_muted = false;
            }
            return true;
        }
    }

    match volume.SetMute(false) {
        Ok(_) => {}
        Err(e) => {
            logger::error(&format!(
                "Failed to restore mute state for '{}': {}",
                state_info.name, e
            ));
            return false;
        }
    }

    if let Some(state) = saved_states.get_mut(device_id) {
        state.script_muted = false;
    }

    if state_info.volume_reduced {
        match volume.SetMasterVolumeLevelScalar(state_info.previous_vol) {
            Ok(_) => {
                if let Some(state) = saved_states.get_mut(device_id) {
                    state.volume_reduced = false;
                }
                logger::info(&format!(
                    "Restored volume level to {}% for device '{}'.",
                    (state_info.previous_vol * 100.0).round() as i32,
                    state_info.name
                ));
            }
            Err(e) => logger::debug(&format!("Could not restore volume scalar: {}", e)),
        }
    }

    logger::info(&format!(
        "Restored previous unmuted state for device '{}'.",
        state_info.name
    ));
    true
}

pub fn run_test_mute() -> bool {
    let enumerator = match get_device_enumerator() {
        Ok(e) => e,
        Err(e) => {
            logger::error(&format!("Failed to create device enumerator: {}", e));
            return false;
        }
    };

    let (default_id, default_name) = crate::audio::devices::get_default_render_device(&enumerator);
    let default_id = match default_id {
        Some(id) => id,
        None => {
            logger::error("No default playback device found.");
            return false;
        }
    };
    let default_name = default_name.unwrap_or_else(|| "Default Playback Device".to_string());

    println!(
        "Testing mute on default device: {} ({})",
        default_name, default_id
    );

    let mut saved_states: HashMap<String, SavedDeviceState> = HashMap::new();
    if !mute_endpoint(&default_id, &default_name, &mut saved_states, None) {
        logger::error("Test mute failed.");
        return false;
    }

    println!("Muted for 2 seconds...");
    std::thread::sleep(std::time::Duration::from_secs(2));

    if !restore_endpoint(&default_id, &mut saved_states) {
        logger::error("Test restore failed.");
        return false;
    }

    println!("Test complete. Audio restored.");
    true
}
