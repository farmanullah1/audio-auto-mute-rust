use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, KEY_ALL_ACCESS, REG_SZ, RegCreateKeyExW, RegDeleteValueW, RegSetValueExW,
};
use windows::core::PCWSTR;

const STARTUP_REG_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const STARTUP_REG_VALUE: &str = "Audio Guardian Rust";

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
    pub theme: String,
    pub start_on_boot: bool,
    pub quiet_hours_enabled: bool,
    pub quiet_hours_start: String,
    pub quiet_hours_end: String,
    pub profiles: HashMap<String, DeviceProfile>,
    pub app_specific_mute_enabled: bool,
    pub app_mute_processes: Vec<String>,
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    #[serde(default = "default_true")]
    pub auto_unmute_on_charging: bool,
    #[serde(default)]
    pub configured_devices: Vec<ConfiguredDevice>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConfiguredDevice {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub priority: u32,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceProfile {
    pub name: String,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub priority: u32,
    pub low_battery_threshold: u32,
    pub safe_volume_cap: Option<u32>,
    pub mute_new_default_only: bool,
    pub pause_media_on_disconnect: bool,
    pub notify_on_disconnect: bool,
}

impl Default for DeviceProfile {
    fn default() -> Self {
        Self {
            name: "Default".to_string(),
            alias: None,
            priority: 0,
            low_battery_threshold: 20,
            safe_volume_cap: None,
            mute_new_default_only: true,
            pause_media_on_disconnect: false,
            notify_on_disconnect: true,
        }
    }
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
            theme: "system".to_string(),
            start_on_boot: false,
            quiet_hours_enabled: false,
            quiet_hours_start: "22:00".to_string(),
            quiet_hours_end: "07:00".to_string(),
            profiles: HashMap::new(),
            app_specific_mute_enabled: false,
            app_mute_processes: Vec::new(),
            minimize_to_tray: true,
            close_to_tray: true,
            auto_unmute_on_charging: true,
            configured_devices: Vec::new(),
        }
    }
}

impl Config {
    pub fn config_dir() -> PathBuf {
        directories::UserDirs::new()
            .map(|d| {
                d.home_dir()
                    .to_path_buf()
                    .join(".config")
                    .join("Audio Guardian Rust")
            })
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default().join("config"))
    }

    pub fn config_path() -> PathBuf {
        Self::config_dir().join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        let mut cfg = if let Ok(data) = std::fs::read_to_string(&path) {
            match serde_json::from_str(&data) {
                Ok(c) => c,
                Err(e) => {
                    tracing::warn!("Failed to parse config: {}", e);
                    Self::default()
                }
            }
        } else {
            Self::default()
        };
        cfg.validate();
        cfg.migrate_legacy_single_device();
        cfg
    }

    fn validate(&mut self) {
        let mut changed = false;

        if self.low_battery_threshold > 100 {
            tracing::warn!(
                "low_battery_threshold {} > 100, clamping to 100",
                self.low_battery_threshold
            );
            self.low_battery_threshold = 100;
            changed = true;
        }

        if self.battery_check_interval_secs <= 0.0 {
            tracing::warn!(
                "battery_check_interval_secs {} <= 0, resetting to 30.0",
                self.battery_check_interval_secs
            );
            self.battery_check_interval_secs = 30.0;
            changed = true;
        }

        if self.poll_interval_secs <= 0.0 {
            tracing::warn!(
                "poll_interval_secs {} <= 0, resetting to 1.0",
                self.poll_interval_secs
            );
            self.poll_interval_secs = 1.0;
            changed = true;
        }

        if let Some(cap) = self.safe_volume_cap
            && cap > 100
        {
            tracing::warn!("safe_volume_cap {} > 100, clamping to 100", cap);
            self.safe_volume_cap = Some(100);
            changed = true;
        }

        // Validate quiet hours format (HH:MM)
        if self.quiet_hours_enabled {
            if !is_valid_time_format(&self.quiet_hours_start) {
                tracing::warn!(
                    "quiet_hours_start '{}' invalid HH:MM, resetting to 22:00",
                    self.quiet_hours_start
                );
                self.quiet_hours_start = "22:00".to_string();
                changed = true;
            }
            if !is_valid_time_format(&self.quiet_hours_end) {
                tracing::warn!(
                    "quiet_hours_end '{}' invalid HH:MM, resetting to 07:00",
                    self.quiet_hours_end
                );
                self.quiet_hours_end = "07:00".to_string();
                changed = true;
            }
        }

        if changed && let Err(e) = self.save() {
            tracing::warn!("Failed to save validated config: {}", e);
        }
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data =
            serde_json::to_string_pretty(self).map_err(|e| std::io::Error::other(e.to_string()))?;
        std::fs::write(path, data)
    }

    pub fn earphone_keywords() -> &'static [&'static str] {
        EARPHONE_KEYWORDS
    }

    pub fn enable_start_on_boot() -> std::io::Result<()> {
        let exe_path = std::env::current_exe()?;
        let exe_path_str = exe_path.to_string_lossy().replace('\\', "\\\\");

        let key_wide: Vec<u16> = STARTUP_REG_KEY.encode_utf16().chain(Some(0)).collect();
        let value_wide: Vec<u16> = STARTUP_REG_VALUE.encode_utf16().chain(Some(0)).collect();

        let subkey = PCWSTR::from_raw(key_wide.as_ptr());
        let value_name = PCWSTR::from_raw(value_wide.as_ptr());

        let mut hkey = windows::Win32::System::Registry::HKEY::default();
        let mut disposition: windows::Win32::System::Registry::REG_CREATE_KEY_DISPOSITION =
            windows::Win32::System::Registry::REG_CREATE_KEY_DISPOSITION(0);
        let result = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                subkey,
                Some(0),
                PCWSTR::null(),
                windows::Win32::System::Registry::REG_OPEN_CREATE_OPTIONS(0),
                KEY_ALL_ACCESS,
                None,
                &mut hkey,
                Some(&mut disposition),
            )
        };

        if result.is_err() {
            return Err(std::io::Error::other("Failed to open startup registry key"));
        }

        let data: Vec<u16> = exe_path_str.encode_utf16().chain(Some(0)).collect();
        let data_bytes =
            unsafe { std::slice::from_raw_parts(data.as_ptr() as *const u8, data.len() * 2) };
        let result = unsafe { RegSetValueExW(hkey, value_name, Some(0), REG_SZ, Some(data_bytes)) };

        unsafe {
            let _ = windows::Win32::System::Registry::RegCloseKey(hkey);
        }

        if result.is_err() {
            return Err(std::io::Error::other(
                "Failed to set startup registry value",
            ));
        }

        Ok(())
    }

    pub fn disable_start_on_boot() -> std::io::Result<()> {
        let key_wide: Vec<u16> = STARTUP_REG_KEY.encode_utf16().chain(Some(0)).collect();
        let value_wide: Vec<u16> = STARTUP_REG_VALUE.encode_utf16().chain(Some(0)).collect();

        let subkey = PCWSTR::from_raw(key_wide.as_ptr());
        let value_name = PCWSTR::from_raw(value_wide.as_ptr());

        let mut hkey = windows::Win32::System::Registry::HKEY::default();
        let mut disposition: windows::Win32::System::Registry::REG_CREATE_KEY_DISPOSITION =
            windows::Win32::System::Registry::REG_CREATE_KEY_DISPOSITION(0);
        let result = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                subkey,
                Some(0),
                PCWSTR::null(),
                windows::Win32::System::Registry::REG_OPEN_CREATE_OPTIONS(0),
                KEY_ALL_ACCESS,
                None,
                &mut hkey,
                Some(&mut disposition),
            )
        };

        if result.is_err() {
            return Err(std::io::Error::other("Failed to open startup registry key"));
        }

        let result = unsafe { RegDeleteValueW(hkey, value_name) };

        unsafe {
            let _ = windows::Win32::System::Registry::RegCloseKey(hkey);
        }

        if result.is_err() {
            return Err(std::io::Error::other(
                "Failed to delete startup registry value",
            ));
        }

        Ok(())
    }

    pub fn migrate_legacy_single_device(&mut self) {
        if self.configured_devices.is_empty()
            && let Some(ref id) = self.earphone_device_id
            && !id.is_empty()
        {
            let name = self
                .earphone_device_name
                .clone()
                .unwrap_or_else(|| "Wireless Earphones".to_string());
            let alias = self.profiles.get(id).and_then(|p| p.alias.clone());
            self.configured_devices.push(ConfiguredDevice {
                id: id.clone(),
                name,
                alias,
                priority: 0,
                enabled: true,
            });
        }
    }

    pub fn get_profile_for_device(&self, device_id: &str) -> DeviceProfile {
        if let Some(p) = self.profiles.get(device_id) {
            return p.clone();
        }
        let lower = device_id.to_lowercase();
        let mut matches: Vec<(&String, &DeviceProfile)> = self
            .profiles
            .iter()
            .filter(|(k, _)| k.to_lowercase() == lower)
            .collect();
        matches.sort_by(|a, b| a.0.cmp(b.0));
        matches
            .into_iter()
            .next()
            .map(|(_, p)| p.clone())
            .unwrap_or_default()
    }

    pub fn upsert_profile(&mut self, device_id: String, mut profile: DeviceProfile) {
        profile.low_battery_threshold = profile.low_battery_threshold.min(100);
        if let Some(cap) = profile.safe_volume_cap {
            profile.safe_volume_cap = Some(cap.min(100));
        }
        if let Some(dev) = self
            .configured_devices
            .iter_mut()
            .find(|d| d.id == device_id)
        {
            dev.alias = profile.alias.clone();
            dev.priority = profile.priority;
        }
        self.profiles.insert(device_id, profile);
    }

    pub fn delete_profile(&mut self, device_id: &str) -> bool {
        self.profiles.remove(device_id).is_some()
    }

    pub fn export_profile_json(&self, device_id: &str) -> Result<String, String> {
        let profile = self.get_profile_for_device(device_id);
        serde_json::to_string_pretty(&profile)
            .map_err(|e| format!("Failed to serialize profile: {}", e))
    }

    pub fn import_profile_json(
        &mut self,
        device_id: String,
        json: &str,
    ) -> Result<DeviceProfile, String> {
        let mut profile: DeviceProfile =
            serde_json::from_str(json).map_err(|e| format!("Invalid profile JSON: {}", e))?;
        if profile.name.trim().is_empty() {
            return Err("Profile name cannot be empty".to_string());
        }
        if profile.low_battery_threshold > 100 {
            return Err("low_battery_threshold must be between 0 and 100".to_string());
        }
        if let Some(cap) = profile.safe_volume_cap
            && cap > 100
        {
            return Err("safe_volume_cap must be between 0 and 100".to_string());
        }
        profile.name = profile.name.trim().to_string();
        self.upsert_profile(device_id, profile.clone());
        Ok(profile)
    }

    pub fn export_backup_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize configuration backup: {}", e))
    }

    pub fn preview_config_import(&self, json: &str) -> Result<(Config, Vec<String>), String> {
        let mut parsed: Config =
            serde_json::from_str(json).map_err(|e| format!("Invalid config JSON: {}", e))?;
        if parsed.low_battery_threshold > 100 {
            return Err("low_battery_threshold must be between 0 and 100".to_string());
        }
        if parsed.battery_check_interval_secs <= 0.0 || parsed.poll_interval_secs <= 0.0 {
            return Err("Intervals must be greater than 0".to_string());
        }
        if let Some(cap) = parsed.safe_volume_cap
            && cap > 100
        {
            return Err("safe_volume_cap must be between 0 and 100".to_string());
        }
        if parsed.quiet_hours_enabled
            && (!is_valid_time_format(&parsed.quiet_hours_start)
                || !is_valid_time_format(&parsed.quiet_hours_end))
        {
            return Err("Quiet hours must be in valid HH:MM format".to_string());
        }
        parsed.migrate_legacy_single_device();

        let mut changes = Vec::new();
        if self.earphone_device_name != parsed.earphone_device_name {
            changes.push(format!(
                "Earphone name: {:?} -> {:?}",
                self.earphone_device_name, parsed.earphone_device_name
            ));
        }
        if self.mute_new_default_only != parsed.mute_new_default_only
            || self.mute_all_non_earphone_outputs != parsed.mute_all_non_earphone_outputs
        {
            changes.push("Mute scope rules will change".to_string());
        }
        if self.restore_on_earphone_reconnect != parsed.restore_on_earphone_reconnect {
            changes.push(format!(
                "Restore on reconnect: {} -> {}",
                self.restore_on_earphone_reconnect, parsed.restore_on_earphone_reconnect
            ));
        }
        if self.low_battery_threshold != parsed.low_battery_threshold {
            changes.push(format!(
                "Low battery threshold: {}% -> {}%",
                self.low_battery_threshold, parsed.low_battery_threshold
            ));
        }
        if self.configured_devices.len() != parsed.configured_devices.len() {
            changes.push(format!(
                "Configured devices: {} -> {}",
                self.configured_devices.len(),
                parsed.configured_devices.len()
            ));
        }
        if self.app_mute_processes != parsed.app_mute_processes {
            changes.push(format!(
                "App mute rules: {} -> {} processes",
                self.app_mute_processes.len(),
                parsed.app_mute_processes.len()
            ));
        }
        if changes.is_empty() {
            changes.push("No major preference differences detected.".to_string());
        }

        Ok((parsed, changes))
    }

    pub fn create_recovery_backup(&self) -> std::io::Result<PathBuf> {
        let dir = Self::config_dir();
        std::fs::create_dir_all(&dir)?;
        let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let backup_path = dir.join(format!("config.backup.{}.json", ts));
        let json = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(&backup_path, json)?;
        Ok(backup_path)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedDeviceState {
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
}

impl SavedDeviceState {
    pub fn new(name: String, previous_mute: bool, previous_vol: f32) -> Self {
        Self {
            name,
            previous_mute,
            previous_vol,
            script_muted: !previous_mute,
            volume_reduced: false,
            capped_volume: None,
            state_changed_at: Some(Instant::now()),
        }
    }
}

pub fn is_valid_time_format(s: &str) -> bool {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 2 {
        return false;
    }
    let ok = parts[0].parse::<u32>().is_ok() && parts[1].parse::<u32>().is_ok();
    if !ok {
        return false;
    }
    let h: u32 = parts[0].parse().unwrap();
    let m: u32 = parts[1].parse().unwrap();
    h < 24 && m < 60
}

pub fn is_quiet_hours(start: &str, end: &str) -> bool {
    let now = chrono::Local::now().format("%H:%M").to_string();
    let start_s = start.to_string();
    let end_s = end.to_string();
    if start_s <= end_s {
        // Normal range: start <= now <= end
        now >= start_s && now <= end_s
    } else {
        // Overnight range: now >= start OR now <= end
        now >= start_s || now <= end_s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_time_format() {
        assert!(is_valid_time_format("00:00"));
        assert!(is_valid_time_format("23:59"));
        assert!(is_valid_time_format("12:30"));
        assert!(is_valid_time_format("09:05"));
    }

    #[test]
    fn test_invalid_time_format() {
        assert!(!is_valid_time_format("25:00"));
        assert!(!is_valid_time_format("24:00"));
        assert!(!is_valid_time_format("12:60"));
        assert!(!is_valid_time_format("12:99"));
        assert!(!is_valid_time_format("abc"));
        assert!(!is_valid_time_format("12:30:45"));
        assert!(!is_valid_time_format("12"));
        assert!(!is_valid_time_format(""));
    }

    #[test]
    fn test_quiet_hours_normal_range() {
        // start <= end: normal day range
        // We can't test exact times without mocking time, but we can verify
        // the function doesn't panic and returns a bool
        let _result = is_quiet_hours("09:00", "17:00");
        let _result2 = is_quiet_hours("22:00", "07:00");
        // Just verify it compiles and returns a bool
        let _ = (_result, _result2);
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn test_config_validation_ranges() {
        let mut cfg = Config::default();
        cfg.low_battery_threshold = 150;
        cfg.battery_check_interval_secs = -5.0;
        cfg.poll_interval_secs = 0.0;
        cfg.safe_volume_cap = Some(200);
        cfg.validate();
        assert_eq!(cfg.low_battery_threshold, 100);
        assert_eq!(cfg.battery_check_interval_secs, 30.0);
        assert_eq!(cfg.poll_interval_secs, 1.0);
        assert_eq!(cfg.safe_volume_cap, Some(100));
    }

    #[test]
    fn test_get_profile_for_device() {
        let mut cfg = Config::default();
        assert_eq!(cfg.get_profile_for_device("nonexistent").name, "Default");
        assert_eq!(
            cfg.get_profile_for_device("nonexistent")
                .low_battery_threshold,
            20
        );

        let custom = DeviceProfile {
            name: "Custom Earphones".to_string(),
            alias: None,
            priority: 0,
            low_battery_threshold: 30,
            safe_volume_cap: Some(50),
            mute_new_default_only: false,
            pause_media_on_disconnect: true,
            notify_on_disconnect: false,
        };
        cfg.profiles
            .insert("test-device-id".to_string(), custom.clone());
        let profile = cfg.get_profile_for_device("test-device-id");
        assert_eq!(profile.name, "Custom Earphones");
        assert_eq!(profile.low_battery_threshold, 30);
        assert_eq!(profile.safe_volume_cap, Some(50));
        assert!(!profile.mute_new_default_only);
        assert!(profile.pause_media_on_disconnect);
        assert!(!profile.notify_on_disconnect);
    }

    #[test]
    fn test_quiet_hours_overnight() {
        // Overnight range: start > end means overnight (e.g., 22:00 to 07:00)
        // Just verify the function doesn't panic and returns a bool
        let _ = crate::config::is_quiet_hours("22:00", "07:00");
        let _ = crate::config::is_quiet_hours("23:00", "06:00");
        let _ = crate::config::is_quiet_hours("00:00", "23:59");
    }

    #[test]
    fn test_quiet_hours_same_day() {
        // Same-day range: start <= end (e.g., 09:00 to 17:00)
        let _ = crate::config::is_quiet_hours("09:00", "17:00");
        let _ = crate::config::is_quiet_hours("00:00", "00:00");
        let _ = crate::config::is_quiet_hours("23:59", "23:59");
    }

    #[test]
    fn test_legacy_config_deserialization_defaults_new_fields() {
        let mut val = serde_json::to_value(Config::default()).unwrap();
        let obj = val.as_object_mut().unwrap();
        obj.remove("minimize_to_tray");
        obj.remove("close_to_tray");
        obj.remove("auto_unmute_on_charging");

        let parsed: Config = serde_json::from_value(val).unwrap();
        assert!(parsed.minimize_to_tray);
        assert!(parsed.close_to_tray);
        assert!(parsed.auto_unmute_on_charging);
        assert!(parsed.configured_devices.is_empty());
    }

    #[test]
    fn test_migrate_legacy_single_device() {
        let mut cfg = Config {
            earphone_device_id: Some("dev-123".to_string()),
            earphone_device_name: Some("My Buds".to_string()),
            ..Default::default()
        };
        cfg.configured_devices.clear();

        cfg.migrate_legacy_single_device();
        assert_eq!(cfg.configured_devices.len(), 1);
        assert_eq!(cfg.configured_devices[0].id, "dev-123");
        assert_eq!(cfg.configured_devices[0].name, "My Buds");
        assert!(cfg.configured_devices[0].enabled);

        // Calling migration again does not duplicate
        cfg.migrate_legacy_single_device();
        assert_eq!(cfg.configured_devices.len(), 1);
    }

    #[test]
    fn test_profile_crud_and_import_export() {
        let mut cfg = Config::default();
        let prof = DeviceProfile {
            name: "Studio Buds".to_string(),
            alias: Some("Work Buds".to_string()),
            priority: 1,
            low_battery_threshold: 25,
            safe_volume_cap: Some(70),
            ..Default::default()
        };

        cfg.upsert_profile("id-1".to_string(), prof);
        assert_eq!(cfg.get_profile_for_device("ID-1").name, "Studio Buds");

        let json = cfg.export_profile_json("id-1").unwrap();
        let imported = cfg.import_profile_json("id-2".to_string(), &json).unwrap();
        assert_eq!(imported.name, "Studio Buds");
        assert_eq!(imported.alias.as_deref(), Some("Work Buds"));

        // Invalid threshold rejected
        let bad_json = json.replace("25", "150");
        assert!(
            cfg.import_profile_json("id-3".to_string(), &bad_json)
                .is_err()
        );

        assert!(cfg.delete_profile("id-1"));
        assert!(!cfg.delete_profile("id-1"));
    }

    #[test]
    fn test_config_backup_export_and_preview_import() {
        let cfg = Config::default();
        let json = cfg.export_backup_json().unwrap();

        let mut modified = cfg.clone();
        modified.low_battery_threshold = 35;
        let mod_json = modified.export_backup_json().unwrap();

        let (parsed, changes) = cfg.preview_config_import(&mod_json).unwrap();
        assert_eq!(parsed.low_battery_threshold, 35);
        assert!(changes.iter().any(|c| c.contains("Low battery threshold")));

        // Invalid threshold should fail validation
        let bad = json.replace(
            "\"low_battery_threshold\": 20",
            "\"low_battery_threshold\": 200",
        );
        assert!(cfg.preview_config_import(&bad).is_err());
    }
}
