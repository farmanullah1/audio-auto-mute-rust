use clap::Parser;
use eframe::egui;
use std::sync::{Arc, Mutex};
use tray_icon::{menu::Menu, menu::MenuItem, Icon, TrayIconBuilder};

#[allow(dead_code)]
pub struct TrayManager {
    _config: Arc<Mutex<crate::config::Config>>,
}

impl TrayManager {
    pub fn new(config: Arc<Mutex<crate::config::Config>>) -> Self {
        Self { _config: config }
    }

    pub fn spawn(self) {
        let icon = create_icon();
        let menu = create_menu();

        let tray = TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip("Audio Guardian Rust")
            .with_menu(Box::new(menu))
            .build()
            .expect("Failed to create tray icon");

        std::mem::forget(tray);
    }
}

fn create_menu() -> Menu {
    let mute_item = MenuItem::new("Toggle Mute", true, None);
    let quit_item = MenuItem::new("Quit", true, None);

    let menu = Menu::new();
    menu.append(&mute_item).ok();
    menu.append(&quit_item).ok();
    menu
}

fn create_icon() -> Icon {
    create_icon_with_color(crate::ui::theme::PRIMARY_COLOR)
}

fn create_icon_with_color(color: egui::Color32) -> Icon {
    let size: u32 = 32;
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for _ in 0..(size * size) {
        pixels.extend_from_slice(&[color.r(), color.g(), color.b(), 255]);
    }
    Icon::from_rgba(pixels, size, size).unwrap()
}

impl Default for crate::ui::AudioGuardianApp {
    fn default() -> Self {
        let cli = crate::cli::Cli::parse_from(vec!["--gui"].iter());
        Self {
            config: Arc::new(Mutex::new(crate::config::Config::default())),
            monitor: Arc::new(Mutex::new(crate::audio::AudioAutoMuteMonitor::default())),
            cli,
            current_view: crate::ui::app::View::Dashboard,
            last_update: std::time::Instant::now(),
            hotkey_pending: false,
        }
    }
}

impl Default for crate::audio::AudioAutoMuteMonitor {
    fn default() -> Self {
        Self {
            enumerator: unsafe {
                windows::Win32::System::Com::CoCreateInstance(
                    &windows::Win32::Media::Audio::MMDeviceEnumerator,
                    None,
                    windows::Win32::System::Com::CLSCTX_ALL,
                )
                .unwrap_unchecked()
            },
            config: Arc::new(Mutex::new(crate::config::Config::default())),
            target_earphone_name: None,
            target_earphone_id: None,
            mute_new_default_only: false,
            mute_all_non_earphone: false,
            restore_on_reconnect: false,
            pause_media: false,
            notify_on_disconnect: false,
            safe_volume_cap: None,
            battery_monitoring_enabled: false,
            battery_check_interval_secs: 30.0,
            low_battery_warning_enabled: false,
            low_battery_threshold: 20,
            tracked_earphone_id: None,
            tracked_earphone_name: None,
            last_default_id: None,
            last_default_name: None,
            was_earphone_active_or_default: false,
            saved_device_states: std::collections::HashMap::new(),
            battery_info: crate::battery::monitor::EarphoneBatteryInfo::default(),
            events: Vec::new(),
            last_battery_check_time: std::time::Instant::now(),
            warned_low_battery: std::collections::HashMap::new(),
            was_charging: None,
            current_profile: None,
            app_specific_mute_enabled: false,
            app_mute_processes: Vec::new(),
            battery_history: Vec::new(),
            history_start: None,
            last_disconnect_time: None,
            last_reconnect_time: None,
        }
    }
}
