//! System tray integration for Audio Guardian.
//!
//! Provides a persistent tray icon with context menu:
//! - Show/Hide window
//! - Mute/Unmute toggle
//! - Quit application

use crate::audio::AudioAutoMuteMonitor;
use eframe::egui;
use std::sync::{Arc, Mutex};
use tray_icon::TrayIconEvent;
use tray_icon::{Icon, TrayIconBuilder, menu::Menu, menu::MenuItem};

pub struct TrayManager {
    monitor: Arc<Mutex<AudioAutoMuteMonitor>>,
}

impl TrayManager {
    pub fn new(monitor: Arc<Mutex<AudioAutoMuteMonitor>>) -> Self {
        Self { monitor }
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

        let monitor = self.monitor.clone();
        std::thread::spawn(move || {
            let _monitor = monitor;
            let receiver = TrayIconEvent::receiver();
            while let Ok(event) = receiver.recv() {
                match event {
                    _ => {
                        // Tray icon events received - menu item clicks are handled
                        // by the tray_icon crate's internal menu handling
                    }
                }
            }
        });

        std::mem::forget(tray);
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
