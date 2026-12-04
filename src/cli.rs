use crate::config::Config;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about = "Windows Audio Auto-Mute Guardian: Mutes speakers when wireless earphones disconnect.", long_about = None)]
pub struct Cli {
    /// List all audio playback endpoints with their names, states, and IDs, then exit.
    #[arg(long = "list-devices")]
    pub list_devices: bool,

    /// Test volume mute control on the default playback device (mutes for 2s, restores, then exits).
    #[arg(long = "test-mute")]
    pub test_mute: bool,

    /// Override EARPHONE_DEVICE_NAME directly from the command line (e.g. --device 'RONiN ECLIPSE').
    #[arg(long = "device")]
    pub device: Option<String>,

    /// Override EARPHONE_DEVICE_ID directly from the command line.
    #[arg(long = "device-id")]
    pub device_id: Option<String>,

    /// Enable RESTORE_ON_EARPHONE_RECONNECT behavior via command line.
    #[arg(long = "restore")]
    pub restore: bool,

    /// Send a Windows Media Play/Pause key event on disconnect to pause background playback.
    #[arg(long = "pause-media")]
    pub pause_media: bool,

    /// Enable native Windows desktop notifications when earphones disconnect.
    #[arg(long = "notify")]
    pub notify: bool,

    /// Disable native Windows desktop notifications on disconnect.
    #[arg(long = "no-notify")]
    pub no_notify: bool,

    /// Cap speaker volume slider to this percentage (0-100) when muting to prevent loud bursts if accidentally unmuted.
    #[arg(long = "safe-volume")]
    pub safe_volume: Option<u32>,

    /// Enable broad protection mode: mute ALL active playback endpoints on disconnect.
    #[arg(long = "mute-all")]
    pub mute_all: bool,

    /// Query and display connected wireless earphone battery percentage, then exit.
    #[arg(long = "battery")]
    pub battery: bool,

    /// Disable background earphone battery monitoring.
    #[arg(long = "no-battery")]
    pub no_battery: bool,

    /// Override BATTERY_CHECK_INTERVAL in seconds (default: 30.0).
    #[arg(long = "battery-interval")]
    pub battery_interval: Option<f64>,

    /// Set logging verbosity level (default: INFO).
    #[arg(long = "log-level", value_enum)]
    pub log_level: Option<LogLevel>,

    /// Shortcut for --log-level DEBUG.
    #[arg(long = "debug")]
    pub debug: bool,

    /// Optional path to write log output.
    #[arg(long = "log-file")]
    pub log_file: Option<String>,

    /// Launch the GUI settings window instead of running in headless mode.
    #[arg(long = "gui")]
    pub gui: bool,
}

#[derive(clap::ValueEnum, Clone, Debug)]
pub enum LogLevel {
    Debug,
    Info,
    Warning,
    Error,
}

impl Cli {
    pub fn apply_to_config(&self, config: &mut Config) {
        if let Some(ref device) = self.device {
            config.earphone_device_name = Some(device.clone());
        }
        if let Some(ref device_id) = self.device_id {
            config.earphone_device_id = Some(device_id.clone());
        }
        if self.restore {
            config.restore_on_earphone_reconnect = true;
        }
        if self.pause_media {
            config.pause_media_on_disconnect = true;
        }
        config.notify_on_disconnect = if self.no_notify {
            false
        } else if self.notify {
            true
        } else {
            config.notify_on_disconnect
        };
        if let Some(cap) = self.safe_volume {
            config.safe_volume_cap = Some(cap);
        }
        if self.mute_all {
            config.mute_all_non_earphone_outputs = true;
        }
        config.battery_monitoring_enabled = if self.no_battery {
            false
        } else {
            config.battery_monitoring_enabled
        };
        if let Some(interval) = self.battery_interval {
            config.battery_check_interval_secs = interval;
        }
        let effective_level = if self.debug {
            "DEBUG"
        } else if let Some(ref level) = self.log_level {
            match level {
                LogLevel::Debug => "DEBUG",
                LogLevel::Info => "INFO",
                LogLevel::Warning => "WARNING",
                LogLevel::Error => "ERROR",
            }
        } else {
            &config.log_level
        };
        config.log_level = effective_level.to_string();
        if let Some(ref log_file) = self.log_file {
            config.log_file = Some(log_file.clone());
        }
    }
}
