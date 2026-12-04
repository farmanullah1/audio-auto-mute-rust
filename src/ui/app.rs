use crate::audio::AudioAutoMuteMonitor;
use crate::cli::Cli;
use crate::config::Config;
use crate::ui::settings::SettingsView;
use crate::ui::status::StatusView;
use eframe::egui;
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub enum View {
    Status,
    Settings,
}

pub struct AudioGuardianApp {
    pub config: Arc<Mutex<Config>>,
    pub monitor: Arc<Mutex<AudioAutoMuteMonitor>>,
    pub cli: Cli,
    pub current_view: View,
    pub status_text: String,
    pub last_update: Instant,
    pub show_settings: bool,
    pub hotkey_pending: bool,
}

impl AudioGuardianApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        config: Arc<Mutex<Config>>,
        monitor: Arc<Mutex<AudioAutoMuteMonitor>>,
        cli: Cli,
    ) -> Self {
        // Apply theme from config
        let config_guard = config.lock().unwrap();
        let theme = config_guard.theme.clone();
        drop(config_guard);

        apply_theme(&cc.egui_ctx, &theme);

        Self {
            config,
            monitor,
            cli,
            current_view: View::Status,
            status_text: "Initializing...".to_string(),
            last_update: Instant::now(),
            show_settings: false,
            hotkey_pending: false,
        }
    }
}

impl eframe::App for AudioGuardianApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Update status from monitor periodically
        if self.last_update.elapsed().as_millis() > 500 {
            if let Ok(mon) = self.monitor.lock() {
                self.status_text = mon.format_status_display();
            }
            self.last_update = Instant::now();
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }

        // Check global hotkey (Ctrl+Alt+M)
        if crate::audio::check_hotkey() {
            self.hotkey_pending = true;
        }

        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Quit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.separator();

                // Theme selector
                ui.label("Theme:");
                let config_guard = self.config.lock().unwrap();
                let mut theme = config_guard.theme.clone();
                drop(config_guard);

                egui::ComboBox::new("theme_selector", "")
                    .selected_text(&theme)
                    .show_ui(ui, |ui| {
                        for t in &["system", "light", "dark"] {
                            ui.selectable_value(&mut theme, t.to_string(), *t);
                        }
                    });

                if theme != self.get_theme() {
                    self.set_theme(ctx, &theme);
                }

                ui.separator();
                ui.label(format!(
                    "Audio Guardian Rust v{}",
                    env!("CARGO_PKG_VERSION")
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Quit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });

        match self.current_view {
            View::Status => {
                StatusView::show(self, ctx);
            }
            View::Settings => {
                SettingsView::show(self, ctx);
            }
        }
    }
}

impl AudioGuardianApp {
    pub fn get_theme(&self) -> String {
        self.config.lock().unwrap().theme.clone()
    }

    pub fn set_theme(&mut self, ctx: &egui::Context, theme: &str) {
        apply_theme(ctx, theme);
        if let Ok(mut cfg) = self.config.lock() {
            cfg.theme = theme.to_string();
            let _ = cfg.save();
        }
    }
}

fn apply_theme(ctx: &egui::Context, theme: &str) {
    match theme {
        "light" => ctx.set_visuals(egui::Visuals::light()),
        "dark" => ctx.set_visuals(egui::Visuals::dark()),
        _ => {
            ctx.set_visuals(egui::Visuals::default());
        }
    }
}
