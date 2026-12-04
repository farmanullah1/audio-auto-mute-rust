//! System tray integration for Audio Guardian.
//!
//! Provides a persistent tray icon with context menu:
//! - Show/Hide window
//! - Mute/Unmute toggle
//! - Quit application

use crate::audio::AudioAutoMuteMonitor;
use crate::ui::AudioGuardianApp;
use std::sync::{Arc, Mutex};
use tray_icon::{menu::Menu, menu::MenuItem, Icon, TrayIconBuilder};
use tray_icon::TrayIconEvent;

pub struct TrayManager {
    app: Arc<Mutex<AudioGuardianApp>>,
}

impl TrayManager {
    pub fn new(app: Arc<Mutex<AudioGuardianApp>>) -> Self {
        Self { app }
    }

    pub fn spawn(mut self) {
        let app = self.app.clone();
        let icon = create_icon();
        let menu = create_menu();

        let tray = TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip("Audio Guardian Rust")
            .with_menu(Box::new(menu))
            .build()
            .expect("Failed to create tray icon");

        self.tray = Some(tray);

        // Event handling thread
        let app_events = app.clone();
        std::thread::spawn(move || {
            let receiver = TrayIconEvent::receiver();
            while let Ok(event) = receiver.recv() {
                match event {
                    TrayIconEvent::MenuItemClick(id, _) => {
                        let id_str = id.to_string();
                        match id_str.as_str() {
                            "show" => {
                                // Show window - handled by showing window
                            }
                            "hide" => {
                                // Hide window
                            }
                            "mute_toggle" => {
                                if let Ok(mut mon) = app_events.lock() {
                                    let _ = crate::audio::mute::mute_endpoint(
                                        "",
                                        "Default",
                                        &mut mon.saved_device_states,
                                        None,
                                    );
                                }
                            }
                            "quit" => {
                                std::process::exit(0);
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        });

        // Keep tray alive forever
        std::mem::forget(self.tray.take().unwrap());
    }
}

fn create_menu() -> Menu {
    let show_item = MenuItem::new("Show", true, None);
    let hide_item = MenuItem::new("Hide", true, None);
    let mute_item = MenuItem::new("Toggle Mute", true, None);
    let quit_item = MenuItem::new("Quit", true, None);

    let menu = Menu::new();
    menu.append(&show_item).ok();
    menu.append(&hide_item).ok();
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
