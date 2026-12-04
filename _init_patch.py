from pathlib import Path

# mute.rs: "already muted" initializer (line ~35)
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
assert old1 in s, "mute.rs already-muted init not found"
p.write_text(s.replace(old1, new1))
print("mute.rs already-muted init patched")

# mute.rs: normal mute initializer (line ~49)
old2 = """        SavedDeviceState {
            name: device_name.to_string(),
            previous_mute: false,
            previous_vol: current_vol,
            script_muted: true,
            volume_reduced: false,
            state_changed_at: Some(Instant::now()),
        },"""
new2 = """        SavedDeviceState {
            name: device_name.to_string(),
            previous_mute: false,
            previous_vol: current_vol,
            script_muted: true,
            volume_reduced: false,
            capped_volume: None,
            state_changed_at: Some(Instant::now()),
        },"""
assert old2 in s, "mute.rs normal-mute init not found"
p.write_text(s.replace(old2, new2))
print("mute.rs normal-mute init patched")

# config.rs: SavedDeviceState::new
p = Path("src/config.rs")
s = p.read_text()
old3 = """    pub fn new(name: String, previous_mute: bool, previous_vol: f32) -> Self {
        Self {
            name,
            previous_mute,
            previous_vol,
            script_muted: !previous_mute,
            volume_reduced: false,
            state_changed_at: Some(Instant::now()),
        }
    }"""
new3 = """    pub fn new(name: String, previous_mute: bool, previous_vol: f32) -> Self {
        Self {
            name,
            previous_mute,
            previous_vol,
            script_muted: !previous_mute,
            volume_reduced: false,
            capped_volume: None,
            state_changed_at: Some(Instant::now()),
        }
    }"""
assert old3 in s, "config.rs SavedDeviceState::new not found"
p.write_text(s.replace(old3, new3))
print("config.rs SavedDeviceState::new patched")
