use crate::audio::devices::{
    discover_tracked_earphone, get_default_render_device, get_device_enumerator,
    get_endpoint_volume, is_device_active, pwstr_to_string,
};
use crate::audio::mute::{mute_endpoint, restore_endpoint};
use crate::audio::session_mute::mute_processes;
use crate::config::{Config, DeviceProfile, SavedDeviceState};
use crate::logger;
use crate::notifications::{show_desktop_notification, trigger_media_pause};
use crate::{EarphoneBatteryInfo, query_bluetooth_battery};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, eConsole, eRender};

/// Audio event for history tracking
#[derive(Debug, Clone)]
pub struct AudioEvent {
    pub timestamp: Instant,
    pub wall_time: chrono::DateTime<chrono::Local>,
    pub event_type: AudioEventType,
    pub device_id: Option<String>,
    pub device_name: Option<String>,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct BatterySample {
    pub timestamp: chrono::DateTime<chrono::Local>,
    pub percent: f64,
}

#[derive(Debug, Clone)]
pub enum AudioEventType {
    Muted,
    Unmuted,
    Disconnected,
    Reconnected,
    ChargingStarted,
    ChargingStopped,
    LowBatteryWarning,
    ProtectionPaused,
    ProtectionResumed,
}

pub struct AudioAutoMuteMonitor {
    pub enumerator: IMMDeviceEnumerator,
    pub config: Arc<Mutex<Config>>,
    pub target_earphone_name: Option<String>,
    pub target_earphone_id: Option<String>,
    pub events: Vec<AudioEvent>,
    pub mute_new_default_only: bool,
    pub mute_all_non_earphone: bool,
    pub restore_on_reconnect: bool,
    pub pause_media: bool,
    pub notify_on_disconnect: bool,
    pub safe_volume_cap: Option<u32>,
    pub battery_monitoring_enabled: bool,
    pub battery_check_interval_secs: f64,
    pub low_battery_warning_enabled: bool,
    pub low_battery_threshold: u32,

    pub tracked_earphone_id: Option<String>,
    pub tracked_earphone_name: Option<String>,
    pub last_default_id: Option<String>,
    pub last_default_name: Option<String>,
    pub was_earphone_active_or_default: bool,
    pub saved_device_states: HashMap<String, SavedDeviceState>,

    pub battery_info: EarphoneBatteryInfo,
    pub last_battery_check_time: Instant,
    pub warned_low_battery: HashMap<String, u32>,
    pub was_charging: Option<bool>,
    pub paused_indefinitely: bool,
    pub paused_until: Option<std::time::Instant>,
    pub current_profile: Option<DeviceProfile>,
    pub app_specific_mute_enabled: bool,
    pub app_mute_processes: Vec<String>,
    pub battery_history: Vec<(f64, f64)>,
    pub battery_samples: std::collections::VecDeque<BatterySample>,
    pub history_start: Option<Instant>,
    pub last_disconnect_time: Option<Instant>,
    pub last_reconnect_time: Option<Instant>,
}

// SAFETY: AudioAutoMuteMonitor holds an IMMDeviceEnumerator obtained under
// COINIT_MULTITHREADED, which makes COM interfaces free-threaded and safe to
// access from any thread. The Mutex serializes all access, so Send/Sync is
// safe as long as callers don't leak raw interface pointers across threads.
unsafe impl Send for AudioAutoMuteMonitor {}
unsafe impl Sync for AudioAutoMuteMonitor {}

impl AudioAutoMuteMonitor {
    pub fn new(config: &Config) -> windows::core::Result<Self> {
        let enumerator = get_device_enumerator()?;
        let config_arc = Arc::new(Mutex::new(config.clone()));
        Self::new_from_enumerator(config, enumerator, config_arc)
    }

    pub fn new_from_enumerator(
        config: &Config,
        enumerator: IMMDeviceEnumerator,
        config_arc: Arc<Mutex<Config>>,
    ) -> windows::core::Result<Self> {
        Ok(Self {
            enumerator,
            config: config_arc,
            target_earphone_name: config.earphone_device_name.clone(),
            target_earphone_id: config.earphone_device_id.clone(),
            mute_new_default_only: config.mute_new_default_only,
            mute_all_non_earphone: config.mute_all_non_earphone_outputs,
            restore_on_reconnect: config.restore_on_earphone_reconnect,
            pause_media: config.pause_media_on_disconnect,
            notify_on_disconnect: config.notify_on_disconnect,
            safe_volume_cap: config.safe_volume_cap,
            battery_monitoring_enabled: config.battery_monitoring_enabled,
            battery_check_interval_secs: config.battery_check_interval_secs,
            low_battery_warning_enabled: config.low_battery_warning_enabled,
            low_battery_threshold: config.low_battery_threshold,
            tracked_earphone_id: None,
            tracked_earphone_name: None,
            last_default_id: None,
            last_default_name: None,
            was_earphone_active_or_default: false,
            saved_device_states: HashMap::new(),
            battery_info: EarphoneBatteryInfo::default(),
            events: Vec::new(),
            last_battery_check_time: Instant::now(),
            warned_low_battery: HashMap::new(),
            was_charging: None,
            current_profile: None,
            app_specific_mute_enabled: config.app_specific_mute_enabled,
            app_mute_processes: config.app_mute_processes.clone(),
            battery_history: Vec::new(),
            battery_samples: std::collections::VecDeque::new(),
            history_start: None,
            last_disconnect_time: None,
            last_reconnect_time: None,
            paused_until: None,
            paused_indefinitely: false,
        })
    }

    pub fn initialize_state(&mut self) {
        let (cur_def_id, cur_def_name) = get_default_render_device(&self.enumerator);
        self.last_default_id = cur_def_id.clone();
        self.last_default_name = cur_def_name.clone();

        let (earphone_id, earphone_name) = discover_tracked_earphone(
            &self.enumerator,
            self.target_earphone_name.as_deref(),
            self.target_earphone_id.as_deref(),
        );
        self.tracked_earphone_id = earphone_id.clone();
        self.tracked_earphone_name = earphone_name.clone();

        if let Some(ref id) = self.tracked_earphone_id {
            let earphone_active = is_device_active(&self.enumerator, id);
            let is_default = self.last_default_id.as_ref() == Some(id);
            self.was_earphone_active_or_default = earphone_active || is_default;

            let status_str = if earphone_active {
                "ACTIVE (Connected)"
            } else {
                "STANDBY (Disconnected / Unplugged)"
            };
            logger::info(&format!(
                "Monitored Earphone: '{}' [{}]",
                self.tracked_earphone_name.as_deref().unwrap_or("Unknown"),
                status_str
            ));
            if is_default {
                logger::info("[ARMED] Earphones are currently the default playback device.");
            } else if earphone_active {
                logger::info("[ARMED] Earphones are connected and ready.");
            } else {
                logger::info("[STANDBY] Waiting for earphones to connect...");
            }
        } else {
            self.was_earphone_active_or_default = false;
            logger::warn("No earphone device identified yet.");
            logger::warn("Connect your wireless earphones or configure EARPHONE_DEVICE_NAME.");
        }

        logger::info(&format!(
            "Current default playback output: '{}'",
            self.last_default_name.as_deref().unwrap_or("None")
        ));

        if self.battery_monitoring_enabled {
            self.refresh_battery(true);
        }
    }

    pub fn check_low_battery_warnings(&mut self, info: &EarphoneBatteryInfo) {
        if !self.low_battery_warning_enabled || !info.is_live {
            return;
        }

        let checks = [
            ("Left earbud", info.left),
            ("Right earbud", info.right),
            ("Charging case", info.case),
            ("Wireless earphone", info.overall),
        ];

        for (label, val) in checks.iter() {
            if let Some(v) = val {
                if *v <= self.effective_threshold() {
                    let last_warned = self.warned_low_battery.get(*label);
                    if last_warned.is_none() || *v < *last_warned.unwrap() - 5 {
                        logger::warn(&format!("WARNING: {} battery is low: {}%", label, v));
                        self.warned_low_battery.insert(label.to_string(), *v);
                        self.record_event(
                            AudioEventType::LowBatteryWarning,
                            self.tracked_earphone_id.clone(),
                            self.tracked_earphone_name.clone(),
                            format!("{} battery is low ({}%)", label, v),
                        );
                        show_desktop_notification(
                            "Audio Guardian - Low Battery",
                            &format!("{} battery is at {}%", label, v),
                        );
                    }
                } else {
                    if let Some(last) = self.warned_low_battery.get(*label)
                        && *v > *last + 5
                    {
                        self.warned_low_battery.remove(*label);
                    }
                }
            }
        }
    }

    pub fn refresh_battery(&mut self, force: bool) -> EarphoneBatteryInfo {
        if !self.battery_monitoring_enabled {
            return self.battery_info.clone();
        }

        let now = Instant::now();
        if !force
            && now
                .duration_since(self.last_battery_check_time)
                .as_secs_f64()
                < self.battery_check_interval_secs
        {
            return self.battery_info.clone();
        }

        self.last_battery_check_time = now;

        let candidates: Vec<String> = if let Some(ref name) = self.target_earphone_name {
            vec![name.clone()]
        } else if let Some(ref name) = self.tracked_earphone_name {
            vec![name.clone()]
        } else {
            Vec::new()
        };

        match query_bluetooth_battery(if candidates.is_empty() {
            None
        } else {
            Some(&candidates)
        }) {
            Ok(mut new_info) => {
                let earphone_active = if let Some(ref id) = self.tracked_earphone_id {
                    is_device_active(&self.enumerator, id)
                } else {
                    false
                };
                new_info.is_live = earphone_active;

                if !new_info.is_live {
                    if new_info.overall.is_none() && self.battery_info.overall.is_some() {
                        new_info.overall = self.battery_info.overall;
                    }
                    if new_info.left.is_none() && self.battery_info.left.is_some() {
                        new_info.left = self.battery_info.left;
                    }
                    if new_info.right.is_none() && self.battery_info.right.is_some() {
                        new_info.right = self.battery_info.right;
                    }
                    if new_info.case.is_none() && self.battery_info.case.is_some() {
                        new_info.case = self.battery_info.case;
                    }
                }

                let changed = new_info.overall != self.battery_info.overall
                    || new_info.left != self.battery_info.left
                    || new_info.right != self.battery_info.right
                    || new_info.case != self.battery_info.case
                    || new_info.is_live != self.battery_info.is_live;

                self.battery_info = new_info.clone();

                if changed
                    && (self.battery_info.overall.is_some()
                        || self.battery_info.left.is_some()
                        || self.battery_info.right.is_some()
                        || self.battery_info.case.is_some())
                {
                    logger::info(&format!(
                        "Battery status: {}",
                        self.battery_info.summary_str()
                    ));
                }

                self.check_low_battery_warnings(&self.battery_info.clone());

                // Record battery history for graph only when a valid reading is available
                let now = Instant::now();
                let elapsed = self.history_start.unwrap_or(now).elapsed().as_secs_f64();
                if self.history_start.is_none() {
                    self.history_start = Some(now);
                }
                if let Some(battery_val) = self
                    .battery_info
                    .overall
                    .or(self.battery_info.left)
                    .or(self.battery_info.right)
                    .filter(|&v| v <= 100)
                {
                    let pct = battery_val as f64;
                    self.battery_history.push((elapsed, pct));
                    if self.battery_history.len() > 100 {
                        self.battery_history.remove(0);
                    }
                    self.battery_samples.push_back(BatterySample {
                        timestamp: chrono::Local::now(),
                        percent: pct,
                    });
                    const MAX_BATTERY_SAMPLES: usize = 1000;
                    while self.battery_samples.len() > MAX_BATTERY_SAMPLES {
                        self.battery_samples.pop_front();
                    }
                }

                self.battery_info.clone()
            }
            Err(e) => {
                logger::debug(&format!("Battery refresh note: {}", e));
                self.battery_info.clone()
            }
        }
    }

    pub fn format_status_display(&self) -> String {
        let earphone_active = if let Some(ref id) = self.tracked_earphone_id {
            is_device_active(&self.enumerator, id)
        } else {
            false
        };
        let conn_str = if earphone_active {
            "Connected"
        } else {
            "Disconnected"
        };

        let (cur_def_id, cur_def_name) = get_default_render_device(&self.enumerator);
        let def_name = cur_def_name.as_deref().unwrap_or("None").to_string();
        let def_status = if cur_def_id.is_some() {
            "Active"
        } else {
            "Inactive"
        };

        let b = &self.battery_info;
        let left_str = b.format_percentage(b.left);
        let right_str = b.format_percentage(b.right);
        let case_str = b.format_percentage(b.case);
        let overall_str = b.format_percentage(b.overall);

        let mut lines: Vec<String> = Vec::new();
        lines.push("=".repeat(50));
        lines.push(" Windows Wireless Earphone Monitor".to_string());
        lines.push("=".repeat(50));
        lines.push(String::new());
        lines.push("Application: Running".to_string());
        lines.push("Persistence: Disabled".to_string());
        lines.push("Startup:     Disabled".to_string());
        lines.push("Admin:       Not required".to_string());
        lines.push(String::new());
        lines.push("Earphones".to_string());
        lines.push("-".repeat(50));
        lines.push(format!("Connection:       {}", conn_str));
        lines.push(format!(
            "Device:           {}",
            self.tracked_earphone_name
                .as_deref()
                .unwrap_or("Auto-Detect")
        ));
        lines.push(format!("Left Earbud:      {}", left_str));
        lines.push(format!("Right Earbud:     {}", right_str));
        lines.push(format!("Charging Case:    {}", case_str));

        if b.overall.is_some() || (b.left.is_none() && b.right.is_none() && b.case.is_none()) {
            lines.push(format!("Overall Battery:  {}", overall_str));
        }

        if b.charging_left.is_some()
            || b.charging_right.is_some()
            || b.charging_case.is_some()
            || b.charging_overall.is_some()
        {
            lines.push(String::new());
            lines.push("Charging:".to_string());
            if let Some(c) = b.charging_left {
                lines.push(format!("Left:            {}", b.format_charging(Some(c))));
            }
            if let Some(c) = b.charging_right {
                lines.push(format!("Right:           {}", b.format_charging(Some(c))));
            }
            if let Some(c) = b.charging_case {
                lines.push(format!("Case:            {}", b.format_charging(Some(c))));
            }
            if b.charging_overall.is_some()
                && b.charging_left.is_none()
                && b.charging_right.is_none()
                && let Some(c) = b.charging_overall
            {
                lines.push(format!("Overall:         {}", b.format_charging(Some(c))));
            }
        }

        lines.push(String::new());
        lines.push("Default Output".to_string());
        lines.push("-".repeat(50));
        lines.push(format!("Device:           {}", def_name));
        lines.push(format!("Status:           {}", def_status));
        lines.push(String::new());
        lines.push("Audio Protection".to_string());
        lines.push("-".repeat(50));
        lines.push(format!(
            "Status:           {}",
            if self.was_earphone_active_or_default {
                "Armed"
            } else {
                "Standby"
            }
        ));
        lines.push(format!(
            "Mute-on-disconnect: {}",
            if self.effective_mute_new_default_only() {
                "Enabled"
            } else {
                "Disabled"
            }
        ));
        lines.push(format!(
            "Desktop Notification: {}",
            if self.effective_notify_on_disconnect() {
                "Enabled"
            } else {
                "Disabled"
            }
        ));
        lines.push(format!(
            "Safe Volume Cap:   {}",
            self.effective_safe_volume_cap()
                .map(|c| format!("{}%", c))
                .unwrap_or_else(|| "Disabled".to_string())
        ));
        lines.push(String::new());
        lines.push("Battery Monitor".to_string());
        lines.push("-".repeat(50));
        lines.push(format!(
            "Status:           {}",
            if self.battery_monitoring_enabled {
                "Active"
            } else {
                "Disabled"
            }
        ));
        lines.push(format!(
            "Refresh interval: {} seconds",
            self.battery_check_interval_secs as u32
        ));
        lines.push(String::new());
        lines.push("Waiting for changes...".to_string());
        lines.push("=".repeat(50));

        lines.join("\n")
    }

    pub fn process_state_transition(
        &mut self,
        _trigger_reason: &str,
        new_default_id: Option<&str>,
    ) -> windows::core::Result<()> {
        if self.tracked_earphone_id.is_none() {
            let (id, name) = discover_tracked_earphone(
                &self.enumerator,
                self.target_earphone_name.as_deref(),
                self.target_earphone_id.as_deref(),
            );
            self.tracked_earphone_id = id.clone();
            self.tracked_earphone_name = name;
        }

        // Load device profile if a tracked earphone is identified
        if let Some(ref id) = self.tracked_earphone_id
            && self.current_profile.is_none()
        {
            let cfg = self.config.lock().unwrap();
            self.current_profile = Some(cfg.get_profile_for_device(id));
        }

        let (cur_def_id, cur_def_name) = if let Some(id) = new_default_id {
            (
                Some(id.to_string()),
                pwstr_to_string_wide(&self.enumerator, id),
            )
        } else {
            get_default_render_device(&self.enumerator)
        };

        let cur_def_id: String = match cur_def_id {
            Some(id) => id,
            None => return Ok(()),
        };

        let earphone_active = if let Some(ref id) = self.tracked_earphone_id {
            is_device_active(&self.enumerator, id)
        } else {
            false
        };

        // Manual pause override: skip automatic transitions while paused
        if self.is_paused() {
            return Ok(());
        }

        // Quiet hours: skip auto-mute during scheduled quiet period
        if self.is_quiet_hours_active() {
            return Ok(());
        }

        let tracked_str = self.tracked_earphone_id.as_deref().unwrap_or("");

        // CASE 1: EARPHONES DISCONNECTED (Scenario A)
        if self.was_earphone_active_or_default && !earphone_active {
            // Disconnect debounce: ignore rapid disconnect/reconnect cycles
            const DEBOUNCE_SEC: f64 = 2.0;
            if let Some(last) = self.last_disconnect_time
                && last.elapsed().as_secs_f64() < DEBOUNCE_SEC
            {
                logger::debug("Disconnect debounce: ignoring rapid disconnect event");
                return Ok(());
            }
            self.last_disconnect_time = Some(Instant::now());

            let mut cur_def_id = cur_def_id.clone();
            let mut cur_def_name = cur_def_name.clone().unwrap_or_default();

            if cur_def_id.is_empty() || cur_def_id == tracked_str {
                for _ in 0..10 {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                    let (new_id, new_name) = get_default_render_device(&self.enumerator);
                    if let Some(nid) = new_id
                        && nid != tracked_str
                    {
                        cur_def_id = nid;
                        cur_def_name = new_name.unwrap_or_default();
                        break;
                    }
                }
            }

            if cur_def_id.is_empty() {
                return Ok(());
            }

            if cur_def_id != tracked_str {
                logger::warn(&format!(
                    "--> Wireless earphones disconnected! Windows switched default output to: '{}'",
                    cur_def_name
                ));

                if self.effective_mute_new_default_only() {
                    let cap = self.effective_safe_volume_cap();
                    let _ = mute_endpoint(
                        &cur_def_id,
                        &cur_def_name,
                        &mut self.saved_device_states,
                        cap,
                    );
                }

                if self.mute_all_non_earphone {
                    let cap = self.effective_safe_volume_cap();
                    if let Err(e) = broad_mute(
                        &self.enumerator,
                        &self.tracked_earphone_id,
                        &cur_def_id,
                        &mut self.saved_device_states,
                        cap,
                    ) {
                        logger::error(&format!("Error executing broad mute: {}", e));
                    }
                }

                if self.effective_notify_on_disconnect() {
                    show_desktop_notification(
                        "Windows Audio Auto-Mute",
                        &format!(
                            "Wireless earphones disconnected! Muted '{}' to protect privacy.",
                            cur_def_name
                        ),
                    );
                }

                if self.effective_pause_media() {
                    trigger_media_pause();
                }

                // App-specific mute: mute configured processes when earphones disconnect
                if self.app_specific_mute_enabled && !self.app_mute_processes.is_empty() {
                    if let Err(e) = mute_processes(&self.enumerator, &self.app_mute_processes, true)
                    {
                        logger::warn(&format!("App-specific mute failed: {}", e));
                    } else {
                        logger::info("App-specific mute: muted configured processes on disconnect");
                    }
                }

                self.was_earphone_active_or_default = false;
                self.last_default_id = Some(cur_def_id.clone());
                self.last_default_name = Some(cur_def_name.clone());

                self.record_event(
                    AudioEventType::Disconnected,
                    self.tracked_earphone_id.clone(),
                    self.tracked_earphone_name.clone(),
                    format!("Earphones disconnected; switched to '{}'", cur_def_name),
                );
                if self.effective_mute_new_default_only() || self.mute_all_non_earphone {
                    self.record_event(
                        AudioEventType::Muted,
                        Some(cur_def_id.clone()),
                        Some(cur_def_name.clone()),
                        format!("Muted '{}' on earphone disconnect", cur_def_name),
                    );
                }

                self.battery_info.is_live = false;
                logger::info(&format!(
                    "Earphones disconnected. Battery values marked as last known: {}",
                    self.battery_info.summary_str()
                ));

                logger::info(
                    "[STANDBY] Protection armed standby. Waiting for earphones to reconnect...",
                );
                return Ok(());
            }
        }

        // CASE 2: MANUAL DEVICE SWITCH (Scenario B)
        if earphone_active
            && cur_def_id != tracked_str
            && self.last_default_id.as_deref() != Some(&cur_def_id)
        {
            logger::info(&format!(
                "Default playback device changed to '{}', but earphones ('{}') are still connected. Treating as manual device switch (Scenario B); no mute applied.",
                cur_def_name.as_deref().unwrap_or("Unknown"),
                self.tracked_earphone_name.as_deref().unwrap_or("Unknown")
            ));
            self.last_default_id = Some(cur_def_id.clone());
            self.last_default_name = cur_def_name.clone();
            self.was_earphone_active_or_default = false;
            return Ok(());
        }

        // CASE 3: EARPHONES RECONNECTED
        if earphone_active && cur_def_id == tracked_str && !self.was_earphone_active_or_default {
            // Reconnect debounce: ignore rapid disconnect/reconnect cycles
            const DEBOUNCE_SEC: f64 = 2.0;
            if let Some(last) = self.last_reconnect_time
                && last.elapsed().as_secs_f64() < DEBOUNCE_SEC
            {
                logger::debug("Reconnect debounce: ignoring rapid reconnect event");
                return Ok(());
            }
            self.last_reconnect_time = Some(Instant::now());

            logger::info(&format!(
                "Wireless earphones reconnected and active as default: '{}'",
                self.tracked_earphone_name.as_deref().unwrap_or("Unknown")
            ));
            self.was_earphone_active_or_default = true;
            logger::info(
                "[ARMED] Earphones are active. Laptop speakers will be muted if disconnected.",
            );
            self.record_event(
                AudioEventType::Reconnected,
                self.tracked_earphone_id.clone(),
                self.tracked_earphone_name.clone(),
                format!(
                    "Earphones '{}' reconnected",
                    self.tracked_earphone_name.as_deref().unwrap_or("Unknown")
                ),
            );

            if self.battery_monitoring_enabled {
                logger::info("Earphones connected. Refreshing battery status...");
                self.refresh_battery(true);
            }

            if self.restore_on_reconnect {
                logger::info("Restoring previous audio states for muted devices...");
                for dev_id in self.saved_device_states.keys().cloned().collect::<Vec<_>>() {
                    restore_endpoint(&dev_id, &mut self.saved_device_states);
                }
            }

            // App-specific unmute: unmute configured processes when earphones reconnect
            if self.app_specific_mute_enabled && !self.app_mute_processes.is_empty() {
                if let Err(e) = mute_processes(&self.enumerator, &self.app_mute_processes, false) {
                    logger::warn(&format!("App-specific unmute failed: {}", e));
                } else {
                    logger::info("App-specific unmute: unmuted configured processes on reconnect");
                }
            }
        }

        self.last_default_id = Some(cur_def_id.clone());
        self.last_default_name = cur_def_name;

        Ok(())
    }

    pub fn heartbeat_check(&mut self) -> windows::core::Result<()> {
        match unsafe { self.enumerator.GetDefaultAudioEndpoint(eRender, eConsole) } {
            Ok(_) => {}
            Err(e) => {
                let hr = e.code().0;
                if hr == -2147023174 || hr == -2147417848 || hr == -2147467259 {
                    logger::warn(
                        "Windows Audio COM service reconnected after system sleep/wake. Re-acquiring...",
                    );
                    match get_device_enumerator() {
                        Ok(new_enum) => {
                            self.enumerator = new_enum;
                            logger::info(
                                "Successfully re-acquired audio device enumerator after system wake.",
                            );
                            // Re-discover tracked earphone with new enumerator
                            let (id, name) = discover_tracked_earphone(
                                &self.enumerator,
                                self.target_earphone_name.as_deref(),
                                self.target_earphone_id.as_deref(),
                            );
                            self.tracked_earphone_id = id.clone();
                            self.tracked_earphone_name = name;
                            if let Some(ref id) = self.tracked_earphone_id {
                                let earphone_active = is_device_active(&self.enumerator, id);
                                let is_default = self.last_default_id.as_ref() == Some(id);
                                self.was_earphone_active_or_default = earphone_active || is_default;
                                logger::info(&format!(
                                    "Re-initialized tracked earphone: '{}' active={}",
                                    self.tracked_earphone_name.as_deref().unwrap_or("Unknown"),
                                    earphone_active
                                ));
                            }
                        }
                        Err(re_err) => {
                            logger::debug(&format!("Re-acquisition note: {}", re_err));
                        }
                    }
                }
            }
        }

        self.process_state_transition("Heartbeat sync", None)?;

        // Charging awareness: auto-unmute owned endpoints when charging starts while in standby
        let auto_unmute_on_charging = self.config.lock().unwrap().auto_unmute_on_charging;
        let is_charging = self
            .battery_info
            .charging_overall
            .or(self.battery_info.charging_left)
            .or(self.battery_info.charging_right)
            .or(self.battery_info.charging_case)
            .unwrap_or(false);
        let was_charging = self.was_charging.replace(is_charging);
        if was_charging != Some(is_charging) {
            let evt_type = if is_charging {
                AudioEventType::ChargingStarted
            } else {
                AudioEventType::ChargingStopped
            };
            self.record_event(
                evt_type,
                self.tracked_earphone_id.clone(),
                self.tracked_earphone_name.clone(),
                if is_charging {
                    "Earphone/case charging started".to_string()
                } else {
                    "Earphone/case charging stopped".to_string()
                },
            );
        }
        if auto_unmute_on_charging
            && was_charging != Some(is_charging)
            && is_charging
            && !self.was_earphone_active_or_default
            && !self.is_paused()
            && !self.is_quiet_hours_active()
            && !self.saved_device_states.is_empty()
        {
            logger::info("Charging started while in standby - restoring app-muted audio");
            let mut restored_any = false;
            for dev_id in self.saved_device_states.keys().cloned().collect::<Vec<_>>() {
                if restore_endpoint(&dev_id, &mut self.saved_device_states) {
                    restored_any = true;
                }
            }
            if restored_any {
                self.record_event(
                    AudioEventType::Unmuted,
                    self.tracked_earphone_id.clone(),
                    self.tracked_earphone_name.clone(),
                    "Charging detected - restored app-muted audio".to_string(),
                );
                show_desktop_notification("Audio Guardian", "Charging detected - audio restored");
            }
        }

        if self.battery_monitoring_enabled {
            let now = Instant::now();
            if now
                .duration_since(self.last_battery_check_time)
                .as_secs_f64()
                >= self.battery_check_interval_secs
            {
                self.refresh_battery(false);
            }
        }

        Ok(())
    }

    pub fn handle_hotkey(&self) -> windows::core::Result<()> {
        let enumerator = get_device_enumerator()?;
        let (def_id, _) = get_default_render_device(&enumerator);
        match def_id {
            Some(id) => {
                let handle = get_endpoint_volume(&enumerator, &id);
                if let Some(vol) = handle {
                    let is_muted = vol.GetMute().unwrap_or(false);
                    let _ = vol.SetMute(!is_muted);
                    let new_state = if !is_muted { "muted" } else { "unmuted" };
                    logger::info(&format!("Hotkey: default audio device {}", new_state));
                    show_desktop_notification(
                        "Audio Guardian",
                        &format!("Default audio device {}", new_state),
                    );
                }
            }
            None => {
                logger::warn("Hotkey: no default audio device found");
            }
        }
        Ok(())
    }

    pub fn record_event(
        &mut self,
        event_type: AudioEventType,
        device_id: Option<String>,
        device_name: Option<String>,
        reason: String,
    ) {
        const MAX_EVENTS: usize = 500;
        self.events.push(AudioEvent {
            timestamp: Instant::now(),
            wall_time: chrono::Local::now(),
            event_type,
            device_id,
            device_name,
            reason,
        });
        if self.events.len() > MAX_EVENTS {
            let drain_count = self.events.len() - MAX_EVENTS;
            self.events.drain(0..drain_count);
        }
    }

    pub fn pause_for(&mut self, duration: std::time::Duration) {
        self.paused_until = Some(Instant::now() + duration);
        self.paused_indefinitely = false;
        logger::info(&format!(
            "Protection paused for {} minutes",
            duration.as_secs() / 60
        ));
        self.record_event(
            AudioEventType::ProtectionPaused,
            self.tracked_earphone_id.clone(),
            self.tracked_earphone_name.clone(),
            format!("Paused by user for {} minutes", duration.as_secs() / 60),
        );
    }

    pub fn pause_indefinitely(&mut self) {
        self.paused_until = None;
        self.paused_indefinitely = true;
        logger::info("Protection paused indefinitely by user");
        self.record_event(
            AudioEventType::ProtectionPaused,
            self.tracked_earphone_id.clone(),
            self.tracked_earphone_name.clone(),
            "Paused indefinitely by user".to_string(),
        );
    }

    pub fn resume_protection(&mut self) {
        let was_paused = self.paused_indefinitely || self.paused_until.is_some();
        self.paused_until = None;
        self.paused_indefinitely = false;
        if was_paused {
            logger::info("Protection resumed by user");
            self.record_event(
                AudioEventType::ProtectionResumed,
                self.tracked_earphone_id.clone(),
                self.tracked_earphone_name.clone(),
                "Protection resumed".to_string(),
            );
        }
    }

    pub fn is_paused(&mut self) -> bool {
        if self.paused_indefinitely {
            return true;
        }
        if let Some(until) = self.paused_until {
            if Instant::now() < until {
                return true;
            }
            self.paused_until = None;
            logger::info("Timed protection pause expired; resuming automatic protection");
            self.record_event(
                AudioEventType::ProtectionResumed,
                self.tracked_earphone_id.clone(),
                self.tracked_earphone_name.clone(),
                "Timed pause expired; resumed".to_string(),
            );
        }
        false
    }

    pub fn pause_remaining(&self) -> Option<std::time::Duration> {
        if self.paused_indefinitely {
            return None;
        }
        self.paused_until
            .and_then(|until| until.checked_duration_since(Instant::now()))
    }

    pub fn is_quiet_hours_active(&self) -> bool {
        let cfg = self.config.lock().unwrap();
        cfg.quiet_hours_enabled
            && crate::config::is_quiet_hours(&cfg.quiet_hours_start, &cfg.quiet_hours_end)
    }

    pub fn rescan_devices(&mut self) {
        let (target_name, target_id, configured_devices) = {
            let cfg = self.config.lock().unwrap();
            (
                cfg.earphone_device_name.clone(),
                cfg.earphone_device_id.clone(),
                cfg.configured_devices.clone(),
            )
        };
        self.target_earphone_name = target_name;
        self.target_earphone_id = target_id;

        let (mut id, mut name) = discover_tracked_earphone(
            &self.enumerator,
            self.target_earphone_name.as_deref(),
            self.target_earphone_id.as_deref(),
        );

        // Multi-device priority fallback: if primary isn't active, pick highest-priority active configured device
        let primary_active = id
            .as_deref()
            .map(|dev_id| is_device_active(&self.enumerator, dev_id))
            .unwrap_or(false);
        if !primary_active && !configured_devices.is_empty() {
            let mut sorted = configured_devices;
            sorted.sort_by_key(|d| d.priority);
            for dev in sorted.into_iter().filter(|d| d.enabled) {
                if is_device_active(&self.enumerator, &dev.id) {
                    id = Some(dev.id);
                    name = Some(dev.alias.unwrap_or(dev.name));
                    break;
                }
            }
        }

        self.tracked_earphone_id = id;
        self.tracked_earphone_name = name;
        if let Some(ref dev_id) = self.tracked_earphone_id {
            let prof = self.config.lock().unwrap().get_profile_for_device(dev_id);
            self.current_profile = Some(prof);
            let active = is_device_active(&self.enumerator, dev_id);
            let (def_id, _) = get_default_render_device(&self.enumerator);
            let is_default = def_id.as_ref() == Some(dev_id);
            self.was_earphone_active_or_default = active || is_default;
        } else {
            self.current_profile = None;
            self.was_earphone_active_or_default = false;
        }
        if self.battery_monitoring_enabled {
            self.refresh_battery(true);
        }
    }

    pub fn is_default_muted(&self) -> Option<bool> {
        let (def_id, _) = get_default_render_device(&self.enumerator);
        let id = def_id?;
        let handle = get_endpoint_volume(&self.enumerator, &id)?;
        handle.GetMute().ok()
    }

    pub fn toggle_default_mute(&mut self) -> Result<bool, String> {
        let (def_id, def_name) = get_default_render_device(&self.enumerator);
        let id = def_id.ok_or_else(|| "No default audio output device found".to_string())?;
        let name = def_name.unwrap_or_else(|| "Default Output".to_string());
        let handle = get_endpoint_volume(&self.enumerator, &id)
            .ok_or_else(|| format!("Could not access volume control for '{}'", name))?;
        let currently_muted = handle
            .GetMute()
            .map_err(|e| format!("Failed to read mute state: {}", e))?;
        let new_muted = !currently_muted;
        handle
            .SetMute(new_muted)
            .map_err(|e| format!("Failed to set mute state: {}", e))?;
        self.record_event(
            if new_muted {
                AudioEventType::Muted
            } else {
                AudioEventType::Unmuted
            },
            Some(id),
            Some(name.clone()),
            format!(
                "User toggled default output '{}': {}",
                name,
                if new_muted { "muted" } else { "unmuted" }
            ),
        );
        Ok(new_muted)
    }

    fn effective_threshold(&self) -> u32 {
        self.current_profile
            .as_ref()
            .map(|p| p.low_battery_threshold)
            .unwrap_or(self.low_battery_threshold)
    }

    fn effective_safe_volume_cap(&self) -> Option<u32> {
        self.current_profile
            .as_ref()
            .and_then(|p| p.safe_volume_cap)
            .or(self.safe_volume_cap)
    }

    fn effective_mute_new_default_only(&self) -> bool {
        self.current_profile
            .as_ref()
            .map(|p| p.mute_new_default_only)
            .unwrap_or(self.mute_new_default_only)
    }

    fn effective_notify_on_disconnect(&self) -> bool {
        self.current_profile
            .as_ref()
            .map(|p| p.notify_on_disconnect)
            .unwrap_or(self.notify_on_disconnect)
    }

    fn effective_pause_media(&self) -> bool {
        self.current_profile
            .as_ref()
            .map(|p| p.pause_media_on_disconnect)
            .unwrap_or(self.pause_media)
    }
}

fn pwstr_to_string_wide(enumerator: &IMMDeviceEnumerator, device_id: &str) -> Option<String> {
    pwstr_to_string_helper(enumerator, device_id)
}

fn pwstr_to_string_helper(_enumerator: &IMMDeviceEnumerator, device_id: &str) -> Option<String> {
    Some(device_id.to_string())
}

pub fn broad_mute(
    enumerator: &IMMDeviceEnumerator,
    tracked_id: &Option<String>,
    cur_def_id: &str,
    saved_states: &mut HashMap<String, SavedDeviceState>,
    safe_volume_cap: Option<u32>,
) -> windows::core::Result<()> {
    let collection = unsafe {
        enumerator.EnumAudioEndpoints(eRender, windows::Win32::Media::Audio::DEVICE_STATE(1))
    }?;
    let count = unsafe { collection.GetCount() }? as usize;

    let tracked_str = tracked_id.as_deref().unwrap_or("");
    for idx in 0..count {
        match unsafe { collection.Item(idx as u32) } {
            Ok(imm) => {
                let dev_id = match unsafe { imm.GetId() } {
                    Ok(id) => pwstr_to_string(id).unwrap_or_default(),
                    Err(_) => continue,
                };
                if dev_id != tracked_str && dev_id != cur_def_id {
                    let name = crate::audio::devices::get_friendly_name(enumerator, &dev_id);
                    let _ = mute_endpoint(&dev_id, &name, saved_states, safe_volume_cap);
                }
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

pub fn register_callbacks(_enumerator: &IMMDeviceEnumerator) -> windows::core::Result<()> {
    Ok(())
}

pub fn unregister_callbacks() {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

    fn make_test_monitor() -> Option<AudioAutoMuteMonitor> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        AudioAutoMuteMonitor::new(&Config::default()).ok()
    }

    #[test]
    fn test_pause_and_resume_lifecycle() {
        let Some(mut mon) = make_test_monitor() else {
            return;
        };
        assert!(!mon.is_paused());
        assert!(mon.pause_remaining().is_none());

        mon.pause_for(Duration::from_secs(60));
        assert!(mon.is_paused());
        assert!(mon.pause_remaining().is_some());

        mon.resume_protection();
        assert!(!mon.is_paused());
        assert!(mon.pause_remaining().is_none());

        mon.pause_indefinitely();
        assert!(mon.is_paused());
        assert!(mon.pause_remaining().is_none());

        mon.resume_protection();
        assert!(!mon.is_paused());
    }

    #[test]
    fn test_low_battery_warning_hysteresis_and_event() {
        let Some(mut mon) = make_test_monitor() else {
            return;
        };
        mon.low_battery_warning_enabled = true;
        mon.low_battery_threshold = 20;

        let mut info = EarphoneBatteryInfo {
            is_live: true,
            left: Some(18),
            ..Default::default()
        };
        mon.check_low_battery_warnings(&info);
        assert_eq!(mon.warned_low_battery.get("Left earbud"), Some(&18));
        assert!(
            mon.events
                .iter()
                .any(|e| matches!(e.event_type, AudioEventType::LowBatteryWarning))
        );

        // Small drop (18 -> 15) should NOT re-warn (hysteresis of 5%)
        let count_before = mon.events.len();
        info.left = Some(15);
        mon.check_low_battery_warnings(&info);
        assert_eq!(mon.events.len(), count_before);
        assert_eq!(mon.warned_low_battery.get("Left earbud"), Some(&18));

        // Recovery above threshold + 5 clears warning
        info.left = Some(30);
        mon.check_low_battery_warnings(&info);
        assert!(!mon.warned_low_battery.contains_key("Left earbud"));
    }

    #[test]
    fn test_record_event_bounded() {
        let Some(mut mon) = make_test_monitor() else {
            return;
        };
        for i in 0..600 {
            mon.record_event(AudioEventType::Muted, None, None, format!("event {}", i));
        }
        assert_eq!(mon.events.len(), 500);
    }
}
