use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const EARPHONE_KEYWORDS: &[&str] = &[
    "headphone",
    "headphones",
    "headset",
    "earphone",
    "earphones",
    "earbuds",
    "airpods",
    "buds",
    "wireless",
    "bluetooth",
    "ronin",
    "wh-",
    "wf-",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub earphone_device_name: Option<String>,
    pub earphone_device_id: Option<String>,
    pub mute_new_default_only: bool,
    pub mute_all_non_earphone_outputs: bool,
    pub restore_on_earphone_reconnect: bool,
    pub pause_media_on_disconnect: bool,
    pub notify_on_disconnect: bool,
    pub safe_volume_cap: Option<u32>,
    pub battery_monitoring_enabled: bool,
    pub battery_check_interval_secs: f64,
    pub low_battery_warning_enabled: bool,
    pub low_battery_threshold: u32,
    pub log_level: String,
    pub log_file: Option<String>,
    pub poll_interval_secs: f64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            earphone_device_name: Some("RONiN ECLIPSE".to_string()),
            earphone_device_id: Some(
                "{0.0.0.00000000}.{73504252-5a55-4e32-8eb1-1a96cc0659e2}".to_string(),
            ),
            mute_new_default_only: true,
            mute_all_non_earphone_outputs: false,
            restore_on_earphone_reconnect: false,
            pause_media_on_disconnect: false,
            notify_on_disconnect: true,
            safe_volume_cap: None,
            battery_monitoring_enabled: true,
            battery_check_interval_secs: 30.0,
            low_battery_warning_enabled: true,
            low_battery_threshold: 20,
            log_level: "INFO".to_string(),
            log_file: None,
            poll_interval_secs: 1.0,
        }
    }
}

impl Config {
    pub fn config_dir() -> PathBuf {
        directories::UserDirs::new()
            .map(|d| d.home_dir().to_path_buf().join(".config").join("Audio Guardian Rust"))
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default().join("config"))
    }

    pub fn config_path() -> PathBuf {
        Self::config_dir().join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(data) = std::fs::read_to_string(&path) {
            match serde_json::from_str(&data) {
                Ok(cfg) => return cfg,
                Err(e) => tracing::warn!("Failed to parse config: {}", e),
            }
        }
        Self::default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = serde_json::to_string_pretty(self).map_err(|e| {
            std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
        })?;
        std::fs::write(path, data)
    }

    pub fn earphone_keywords() -> &'static [&'static str] {
        EARPHONE_KEYWORDS
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedDeviceState {
    pub name: String,
    pub previous_mute: bool,
    pub previous_vol: f32,
    pub script_muted: bool,
    pub volume_reduced: bool,
}

impl SavedDeviceState {
    pub fn new(name: String, previous_mute: bool, previous_vol: f32) -> Self {
        Self {
            name,
            previous_mute,
            previous_vol,
            script_muted: !previous_mute,
            volume_reduced: false,
        }
    }
}
