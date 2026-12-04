from pathlib import Path
p = Path("src/audio/mute.rs")
s = p.read_text()

old = """    if state_info.volume_reduced {
        if control.set_scalar(state_info.previous_vol).is_ok() {
            if let Some(state) = saved_states.get_mut(device_id) {
                state.volume_reduced = false;
            }
            logger::info(&format!(
                "Restored volume level to {}% for device '{}'.",
                (state_info.previous_vol * 100.0).round() as i32,
                state_info.name
            ));
        }
    }"""

new = """    if state_info.volume_reduced {
        let current_vol = control.get_scalar().unwrap_or(0.0);
        let user_changed_volume = match state_info.capped_volume {
            Some(capped) => (current_vol - capped).abs() > 1e-6,
            None => false,
        };
        if !user_changed_volume {
            if control.set_scalar(state_info.previous_vol).is_ok() {
                if let Some(state) = saved_states.get_mut(device_id) {
                    state.volume_reduced = false;
                }
                logger::info(&format!(
                    "Restored volume level to {}% for device '{}'.",
                    (state_info.previous_vol * 100.0).round() as i32,
                    state_info.name
                ));
            }
        } else {
            logger::info(&format!(
                "Not restoring old volume for device '{}' - current volume differs from the app-set value (user may have changed it).",
                state_info.name
            ));
        }
    }"""

assert old in s, "restore block not found"
p.write_text(s.replace(old, new))
print("mute.rs restore block patched")
