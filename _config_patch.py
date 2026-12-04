from pathlib import Path
p = Path("src/config.rs")
s = p.read_text()
old = """pub struct SavedDeviceState {
    pub name: String,
    pub previous_mute: bool,
    pub previous_vol: f32,
    pub script_muted: bool,
    pub volume_reduced: bool,
    #[serde(skip_serializing, skip_deserializing)]
    pub state_changed_at: Option<Instant>,
}"""
new = """pub struct SavedDeviceState {
    pub name: String,
    pub previous_mute: bool,
    pub previous_vol: f32,
    pub script_muted: bool,
    pub volume_reduced: bool,
    /// Volume the app last set on this endpoint (when it capped volume). Used to
    /// detect whether the user has since changed the volume, so a stale restore
    /// does not overwrite a newer user choice.
    #[serde(skip_serializing, skip_deserializing)]
    pub capped_volume: Option<f32>,
    #[serde(skip_serializing, skip_deserializing)]
    pub state_changed_at: Option<Instant>,
}"""
assert old in s, "SavedDeviceState struct not found"
p.write_text(s.replace(old, new))
print("config.rs SavedDeviceState patched")
