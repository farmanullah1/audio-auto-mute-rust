//! Diagnostics and sanitized support bundle generation.

use crate::audio::AudioAutoMuteMonitor;
use crate::audio::devices::{get_default_render_device, is_device_active, list_render_devices};
use crate::config::Config;

#[derive(Debug, Clone)]
pub struct DiagnosticsReport {
    pub app_version: String,
    pub arch: String,
    pub endpoint_count: usize,
    pub default_output_available: bool,
    pub default_output_name: String,
    pub tracked_earphone_configured: bool,
    pub tracked_earphone_active: bool,
    pub battery_data_available: bool,
    pub battery_summary: String,
    pub config_path_redacted: String,
    pub log_file_redacted: String,
    pub event_count: usize,
    pub quiet_hours_enabled: bool,
    pub app_mute_rules_count: usize,
}

/// Redacts user-specific Windows paths (e.g. `C:\Users\<user>\...`) and Windows audio
/// endpoint GUIDs (`{0.0.0.00000000}.{...}`) from diagnostic text.
pub fn redact_sensitive(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let lower = input.to_lowercase();
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        // Redact C:\Users\<username>
        if lower[i..].starts_with(":\\users\\") && i >= 1 {
            out.push_str(":\\Users\\[REDACTED]");
            i += ":\\users\\".len();
            while i < bytes.len() && bytes[i] != b'\\' && bytes[i] != b'/' && bytes[i] != b' ' {
                i += 1;
            }
            continue;
        }
        // Redact Windows MMDevice IDs like {0.0.0.00000000}.{uuid}
        if lower[i..].starts_with("{0.0.")
            && let Some(end_rel) = input[i..].find(' ')
        {
            out.push_str("[REDACTED_DEVICE_ID]");
            i += end_rel;
            continue;
        } else if lower[i..].starts_with("{0.0.") {
            out.push_str("[REDACTED_DEVICE_ID]");
            break;
        }

        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

pub fn collect_diagnostics(config: &Config, monitor: &AudioAutoMuteMonitor) -> DiagnosticsReport {
    let endpoints = list_render_devices(&monitor.enumerator);
    let (def_id, def_name) = get_default_render_device(&monitor.enumerator);
    let tracked_active = monitor
        .tracked_earphone_id
        .as_deref()
        .map(|id| is_device_active(&monitor.enumerator, id))
        .unwrap_or(false);

    let b = &monitor.battery_info;
    let battery_available =
        b.overall.is_some() || b.left.is_some() || b.right.is_some() || b.case.is_some();

    let cfg_path = Config::config_path().display().to_string();
    let log_path = config
        .log_file
        .clone()
        .unwrap_or_else(|| "Console only (no log file configured)".to_string());

    DiagnosticsReport {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        arch: std::env::consts::ARCH.to_string(),
        endpoint_count: endpoints.len(),
        default_output_available: def_id.is_some(),
        default_output_name: redact_sensitive(def_name.as_deref().unwrap_or("None")),
        tracked_earphone_configured: config.earphone_device_id.is_some()
            || config.earphone_device_name.is_some(),
        tracked_earphone_active: tracked_active,
        battery_data_available: battery_available,
        battery_summary: b.summary_str(),
        config_path_redacted: redact_sensitive(&cfg_path),
        log_file_redacted: redact_sensitive(&log_path),
        event_count: monitor.events.len(),
        quiet_hours_enabled: config.quiet_hours_enabled,
        app_mute_rules_count: config.app_mute_processes.len(),
    }
}

pub fn format_sanitized_bundle(report: &DiagnosticsReport) -> String {
    format!(
        "=== Audio Guardian Rust — Sanitized Diagnostics ===\n\
         Version: {}\n\
         Architecture: {}\n\
         Playback Endpoints Detected: {}\n\
         Default Output Available: {}\n\
         Default Output: {}\n\
         Tracked Earphone Configured: {}\n\
         Tracked Earphone Active: {}\n\
         Battery Telemetry Available: {}\n\
         Battery Summary: {}\n\
         Quiet Hours Enabled: {}\n\
         App Mute Rules: {}\n\
         Recorded Session Events: {}\n\
         Config Path: {}\n\
         Log File: {}\n",
        report.app_version,
        report.arch,
        report.endpoint_count,
        report.default_output_available,
        report.default_output_name,
        report.tracked_earphone_configured,
        report.tracked_earphone_active,
        report.battery_data_available,
        report.battery_summary,
        report.quiet_hours_enabled,
        report.app_mute_rules_count,
        report.event_count,
        report.config_path_redacted,
        report.log_file_redacted,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_redact_sensitive_paths_and_device_ids() {
        let raw_path = r"C:\Users\alice\AppData\Roaming\Audio Guardian Rust\config.json";
        let redacted_path = redact_sensitive(raw_path);
        assert!(!redacted_path.contains("alice"));
        assert!(redacted_path.contains("[REDACTED]"));

        let raw_id = "Device {0.0.0.00000000}.{73504252-5a55-4e32-8eb1-1a96cc0659e2} active";
        let redacted_id = redact_sensitive(raw_id);
        assert!(!redacted_id.contains("73504252"));
        assert!(redacted_id.contains("[REDACTED_DEVICE_ID]"));
    }
}
