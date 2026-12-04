pub mod callbacks;
pub mod devices;
pub mod hotkey;
pub mod mute;
pub mod session_mute;

pub use crate::config::SavedDeviceState;
pub use callbacks::broad_mute;
pub use callbacks::register_callbacks;
pub use callbacks::unregister_callbacks;
pub use callbacks::{AudioAutoMuteMonitor, AudioEvent, AudioEventType, BatterySample};
pub use devices::AudioVolumeHandle;
pub use devices::RenderDeviceInfo;
pub use devices::discover_tracked_earphone;
pub use devices::get_default_render_device;
pub use devices::get_device_enumerator;
pub use devices::get_device_state;
pub use devices::get_endpoint_volume;
pub use devices::get_friendly_name;
pub use devices::is_device_active;
pub use devices::list_render_devices;
pub use devices::print_devices_summary;
pub use devices::pwstr_to_string;
pub use hotkey::{check_hotkey, start_hotkey_polling};
pub use mute::mute_endpoint;
pub use mute::restore_endpoint;
pub use mute::run_test_mute;
pub use session_mute::{
    AudioSessionInfo, are_processes_muted, current_process_name, list_audio_sessions,
    mute_processes,
};
