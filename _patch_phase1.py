from pathlib import Path

def patch(path, old, new, label):
    p = Path(path)
    s = p.read_text()
    assert old in s, f"{label}: old block not found in {path}"
    p.write_text(s.replace(old, new))
    print(f"{label}: patched {path}")

# mute.rs: record the volume the app set, so restore can detect user changes
mute_path = "C:/Users/farma/Desktop/python script/Audio Guardian Rust/src/audio/mute.rs"
mute_old = """            if let Some(state) = saved_states.get_mut(device_id) {
                state.volume_reduced = true;
            }"""
mute_new = """            if let Some(state) = saved_states.get_mut(device_id) {
                state.volume_reduced = true;
                state.capped_volume = Some(safe_scalar);
            }"""
patch(mute_path, mute_old, mute_new, "mute.rs")

# callbacks.rs: only re-apply the pre-cap volume when the user has not
# changed it since the app set it (plan 6.2 #5).
cb_path = "C:/Users/farma/Desktop/python script/Audio Guardian Rust/src/audio/callbacks.rs"
cb_old = """    if state_info.volume_reduced {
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
cb_new = """    if state_info.volume_reduced {
        // Do not blindly restore an old volume over a newer user choice.
        // Only re-apply the pre-cap volume when the endpoint is still at the
        // volume the app set (capped_volume), i.e. the user has not changed it.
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
patch(cb_path, cb_old, cb_new, "callbacks.rs")

print("All patches applied.")
