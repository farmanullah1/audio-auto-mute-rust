from pathlib import Path

# 1. Remove unused import in callbacks.rs test module
p = Path("src/audio/callbacks.rs")
s = p.read_text()
old_imp = "    use crate::audio::devices::EndpointProvider;\n"
assert old_imp in s, "EndpointProvider import not found"
s = s.replace(old_imp, "")
print("removed unused EndpointProvider import")

# 2. Add #[derive(Default)] to FakeEndpointProvider
old_struct = """/// Fake COM audio endpoint operations used by unit tests.
pub struct FakeEndpointProvider {"""
new_struct = """/// Fake COM audio endpoint operations used by unit tests.
#[derive(Default)]
pub struct FakeEndpointProvider {"""
assert old_struct in s, "FakeEndpointProvider struct not found"
s = s.replace(old_struct, new_struct)
print("added #[derive(Default)] to FakeEndpointProvider")

# 3. Remove unnecessary to_string at callbacks.rs:1524
old_ts = '            restore_endpoint_with_control(&"owned-speakers".to_string(), &mut saved, &FakeUnmute);'
new_ts = '            restore_endpoint_with_control("owned-speakers", &mut saved, &FakeUnmute);'
assert old_ts in s, "unnecessary to_string not found"
s = s.replace(old_ts, new_ts)
print("fixed unnecessary to_string")

# 4. Remove assertions-on-constants (keep the const definitions)
old_asserts = """        const DISCONNECT_DEBOUNCE: f64 = 2.0;
        const RECONNECT_DEBOUNCE: f64 = 2.0;
        assert!(DISCONNECT_DEBOUNCE > 0.0);
        assert!(RECONNECT_DEBOUNCE > 0.0);"""
new_asserts = """        const DISCONNECT_DEBOUNCE: f64 = 2.0;
        const RECONNECT_DEBOUNCE: f64 = 2.0;"""
assert old_asserts in s, "debounce asserts not found"
s = s.replace(old_asserts, new_asserts)
print("removed assertions-on-constants")

p.write_text(s)
print("callbacks.rs updated")

# 5. Restructure nested if-lets in devices.rs RealEndpointProvider::enumerate_playback_endpoints
p = Path("src/audio/devices.rs")
s = p.read_text()
old_ifs = """        for idx in 0..count {
            if let Ok(imm) = unsafe { collection.Item(idx as u32) } {
                if let Ok(id_pwstr) = unsafe { imm.GetId() } {
                    if let Some(id) = pwstr_to_string(id_pwstr) {
                        if !id.is_empty() {
                            ids.push(id);
                        }
                    }
                }
            }
        }"""
new_ifs = """        for idx in 0..count {
            if let Ok(imm) = unsafe { collection.Item(idx as u32) }
                && let Ok(id_pwstr) = unsafe { imm.GetId() }
                && let Some(id) = pwstr_to_string(id_pwstr)
                && !id.is_empty()
            {
                ids.push(id);
            }
        }"""
assert old_ifs in s, "devices.rs nested if-lets not found"
p.write_text(s.replace(old_ifs, new_ifs))
print("devices.rs if-let chain restructured")

# 6. Collapse capping ifs in mute.rs
p = Path("src/audio/mute.rs")
s = p.read_text()
old_cap_if = """        if current_vol > safe_scalar {
            if control.set_scalar(safe_scalar).is_ok() {
                if let Some(state) = saved_states.get_mut(device_id) {
                    state.volume_reduced = true;
                    state.capped_volume = Some(safe_scalar);
                }
                logger::info(&format!(
                    "Capped volume slider of '{}' from {}% to safe level {}%.",
                    device_name, vol_pct, cap
                ));
            }
        }"""
new_cap_if = """        if current_vol > safe_scalar && control.set_scalar(safe_scalar).is_ok() {
            if let Some(state) = saved_states.get_mut(device_id) {
                state.volume_reduced = true;
                state.capped_volume = Some(safe_scalar);
            }
            logger::info(&format!(
                "Capped volume slider of '{}' from {}% to safe level {}%.",
                device_name, vol_pct, cap
            ));
        }"""
assert old_cap_if in s, "mute.rs capping ifs not found"
p.write_text(s.replace(old_cap_if, new_cap_if))
print("mute.rs capping ifs collapsed")
