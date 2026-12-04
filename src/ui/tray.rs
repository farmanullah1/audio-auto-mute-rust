//! System tray integration for Audio Guardian.
//!
//! Provides a branded tray icon with interactive context menu:
//! - Open Audio Guardian
//! - Protection status indicator (disabled row)
//! - Pause / Resume protection
//! - Mute / Unmute default output
//! - Rescan devices
//! - Settings
//! - Quit

use eframe::egui;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{ClickType, Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayCommand {
    OpenWindow,
    ToggleWindow,
    TogglePause,
    ToggleMute,
    RescanDevices,
    OpenSettings,
    Quit,
}

pub struct TrayManager {
    tray: TrayIcon,
    status_item: MenuItem,
    pause_item: MenuItem,
    mute_item: MenuItem,
    shutdown: Arc<AtomicBool>,
    last_tooltip: String,
    last_paused: Option<bool>,
    last_armed: Option<bool>,
    last_muted: Option<Option<bool>>,
}

struct MenuIds {
    open: MenuId,
    pause: MenuId,
    mute: MenuId,
    rescan: MenuId,
    settings: MenuId,
    quit: MenuId,
}

impl TrayManager {
    /// Creates the system tray icon on the current (GUI/message-loop) thread
    /// and spawns a listener thread forwarding menu and click events.
    pub fn new(
        repaint_ctx: Option<egui::Context>,
    ) -> Result<(Self, Receiver<TrayCommand>), String> {
        let open_item = MenuItem::new("Open Audio Guardian", true, None);
        let status_item = MenuItem::new("Protection: Initializing...", false, None);
        let pause_item = MenuItem::new("Pause protection", true, None);
        let mute_item = MenuItem::new("Mute default output", true, None);
        let rescan_item = MenuItem::new("Rescan devices", true, None);
        let settings_item = MenuItem::new("Settings", true, None);
        let quit_item = MenuItem::new("Quit", true, None);

        let ids = MenuIds {
            open: open_item.id().clone(),
            pause: pause_item.id().clone(),
            mute: mute_item.id().clone(),
            rescan: rescan_item.id().clone(),
            settings: settings_item.id().clone(),
            quit: quit_item.id().clone(),
        };

        let menu = Menu::new();
        let _ = menu.append(&open_item);
        let _ = menu.append(&status_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&pause_item);
        let _ = menu.append(&mute_item);
        let _ = menu.append(&rescan_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&settings_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&quit_item);

        let icon = create_branded_icon(crate::ui::theme::PRIMARY_COLOR);
        let tray = TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip("Audio Guardian")
            .with_menu(Box::new(menu))
            .build()
            .map_err(|e| format!("Failed to create tray icon: {}", e))?;

        let (tx, rx) = mpsc::channel();
        let shutdown = Arc::new(AtomicBool::new(false));
        spawn_event_listener(ids, tx, Arc::clone(&shutdown), repaint_ctx);

        Ok((
            Self {
                tray,
                status_item,
                pause_item,
                mute_item,
                shutdown,
                last_tooltip: String::new(),
                last_paused: None,
                last_armed: None,
                last_muted: None,
            },
            rx,
        ))
    }

    /// Updates tray tooltip, icon color, and menu item labels when state changes.
    pub fn update_state(
        &mut self,
        armed: bool,
        paused: bool,
        default_muted: Option<bool>,
        device_name: Option<&str>,
    ) {
        let state_label = if paused {
            "Paused"
        } else if armed {
            "Protected"
        } else {
            "Standby"
        };

        let dev_part = device_name.unwrap_or("No device");
        let tooltip = format!("Audio Guardian — {} ({})", state_label, dev_part);
        if tooltip != self.last_tooltip {
            let _ = self.tray.set_tooltip(Some(&tooltip));
            self.last_tooltip = tooltip;
        }

        if self.last_paused != Some(paused) || self.last_armed != Some(armed) {
            self.status_item
                .set_text(format!("Protection: {}", state_label));
            self.pause_item.set_text(if paused {
                "Resume protection"
            } else {
                "Pause protection"
            });

            let color = if paused {
                crate::ui::theme::WARNING_COLOR
            } else if armed {
                crate::ui::theme::SUCCESS_COLOR
            } else {
                crate::ui::theme::PRIMARY_COLOR
            };
            let _ = self.tray.set_icon(Some(create_branded_icon(color)));
            self.last_paused = Some(paused);
            self.last_armed = Some(armed);
        }

        if self.last_muted != Some(default_muted) {
            let mute_label = match default_muted {
                Some(true) => "Unmute default output",
                _ => "Mute default output",
            };
            self.mute_item.set_text(mute_label);
            self.last_muted = Some(default_muted);
        }
    }
}

impl Drop for TrayManager {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
    }
}

fn spawn_event_listener(
    ids: MenuIds,
    tx: Sender<TrayCommand>,
    shutdown: Arc<AtomicBool>,
    repaint_ctx: Option<egui::Context>,
) {
    std::thread::Builder::new()
        .name("tray-event-listener".to_string())
        .spawn(move || {
            let menu_rx = MenuEvent::receiver();
            let tray_rx = TrayIconEvent::receiver();

            while !shutdown.load(Ordering::SeqCst) {
                while let Ok(event) = menu_rx.try_recv() {
                    let cmd = if event.id == ids.open {
                        Some(TrayCommand::OpenWindow)
                    } else if event.id == ids.pause {
                        Some(TrayCommand::TogglePause)
                    } else if event.id == ids.mute {
                        Some(TrayCommand::ToggleMute)
                    } else if event.id == ids.rescan {
                        Some(TrayCommand::RescanDevices)
                    } else if event.id == ids.settings {
                        Some(TrayCommand::OpenSettings)
                    } else if event.id == ids.quit {
                        Some(TrayCommand::Quit)
                    } else {
                        None
                    };

                    if let Some(c) = cmd {
                        if tx.send(c).is_err() {
                            return;
                        }
                        if let Some(ref ctx) = repaint_ctx {
                            ctx.request_repaint();
                        }
                    }
                }

                while let Ok(event) = tray_rx.try_recv() {
                    let trigger = matches!(event.click_type, ClickType::Left | ClickType::Double);
                    if trigger {
                        if tx.send(TrayCommand::ToggleWindow).is_err() {
                            return;
                        }
                        if let Some(ref ctx) = repaint_ctx {
                            ctx.request_repaint();
                        }
                    }
                }

                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        })
        .ok();
}

/// Generates a 32x32 RGBA shield-and-audio icon with anti-aliased edges.
fn create_branded_icon(accent: egui::Color32) -> Icon {
    let size: u32 = 32;
    let mut pixels = vec![0u8; (size * size * 4) as usize];
    let center = 15.5_f32;

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32;
            let fy = y as f32;
            let dx = (fx - center).abs();
            // Shield silhouette: rounded top, tapering bottom
            let half_w = if fy < 16.0 {
                11.5
            } else {
                (11.5 - (fy - 16.0) * 0.72).max(0.0)
            };
            let in_y = (3.0..=29.0).contains(&fy);
            let in_shield = in_y && dx <= half_w;

            if in_shield {
                let idx = ((y * size + x) * 4) as usize;
                // Inner white audio dot/bar motif
                let dist_center = ((fx - center).powi(2) + (fy - 15.0).powi(2)).sqrt();
                let is_inner =
                    dist_center <= 4.0 || ((dist_center - 6.8).abs() <= 1.1 && fx > center - 1.0);

                if is_inner {
                    pixels[idx] = 255;
                    pixels[idx + 1] = 255;
                    pixels[idx + 2] = 255;
                    pixels[idx + 3] = 255;
                } else {
                    pixels[idx] = accent.r();
                    pixels[idx + 1] = accent.g();
                    pixels[idx + 2] = accent.b();
                    pixels[idx + 3] = 255;
                }
            }
        }
    }

    Icon::from_rgba(pixels, size, size).expect("32x32 RGBA tray icon")
}
