from pathlib import Path
p = Path("src/audio/mute.rs")
s = p.read_text()
old1 = """            SavedDeviceState {
                name: device_name.to_string(),
                previous_mute: true,
                previous_vol: current_vol,
                script_muted: false,
                volume_reduced: false,
                state_changed_at: Some(Instant::now()),
            },"""
new1 = """            SavedDeviceState {
                name: device_name.to_string(),
                previous_mute: true,
                previous_vol: current_vol,
                script_muted: false,
                volume_reduced: false,
                capped_volume: None,
                state_changed_at: Some(Instant::now()),
            },"""
cnt = s.count(old1)
print("old1 occurrences:", cnt)
assert cnt == 1, f"expected 1 occurrence, found {cnt}"
p.write_text(s.replace(old1, new1))
print("written")
