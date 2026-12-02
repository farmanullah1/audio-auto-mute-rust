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
}

impl AudioGuardianApp {
    pub fn new(
        _cc: &eframe::CreationContext<'_>,
        config: Arc<Mutex<Config>>,
        monitor: Arc<Mutex<AudioAutoMuteMonitor>>,
        cli: Cli,
    ) -> Self {
        Self {
            config,
            monitor,
            cli,
            current_view: View::Status,
            status_text: "Initializing...".to_string(),
            last_update: Instant::now(),
            show_settings: false,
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

        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("File").clicked() {
                    // simple placeholder
                }
                if ui.button("View").clicked() {
                    match self.current_view {
                        View::Status => self.current_view = View::Settings,
                        View::Settings => self.current_view = View::Status,
                    }
                }
                ui.separator();
                ui.label(format!("Audio Guardian Rust v{}", env!("CARGO_PKG_VERSION")));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Quit").clicked() {
                        std::process::exit(0);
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
