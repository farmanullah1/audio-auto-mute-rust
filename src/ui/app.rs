use crate::audio::AudioAutoMuteMonitor;
use crate::cli::Cli;
use crate::config::Config;
use crate::ui::sidebar::Sidebar;
use crate::ui::theme::apply_theme;
use crate::ui::views::{
    AppAudioView, AutomationView, DashboardView, DevicesView, HelpAboutView,
    HistoryView, SettingsView, SetupWizard,
};
use eframe::egui;
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(PartialEq, Clone)]
pub enum View {
    Dashboard,
    Devices,
    Automation,
    AppAudio,
    History,
    Settings,
    HelpAbout,
    SetupWizard,
}

pub struct AudioGuardianApp {
    pub config: Arc<Mutex<Config>>,
    pub monitor: Arc<Mutex<AudioAutoMuteMonitor>>,
    pub cli: Cli,
    pub current_view: View,
    pub last_update: Instant,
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
            config: config.clone(),
            monitor,
            cli,
            current_view: if config.lock().unwrap().earphone_device_id.is_some() {
                View::Dashboard
            } else {
                View::SetupWizard
            },
            last_update: Instant::now(),
            hotkey_pending: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_guardian_app_default_construction() {
        let config = Arc::new(Mutex::new(Config::default()));
        let monitor = Arc::new(Mutex::new(AudioAutoMuteMonitor::default()));
        let cli = Cli::parse_from(vec![]);
        let cc = eframe::CreationContext::default();
        let _app = AudioGuardianApp::new(&cc, config.clone(), monitor.clone(), cli.clone());
    }
}

impl eframe::App for AudioGuardianApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Update status from monitor periodically
        if self.last_update.elapsed().as_millis() > 500 {
            if let Ok(_mon) = self.monitor.lock() {
                // Status text is shown in sidebar header
            }
            self.last_update = Instant::now();
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }

        // Check global hotkey (Ctrl+Alt+M)
        if crate::audio::check_hotkey() {
            self.hotkey_pending = true;
        }

        // Sidebar + main content layout
        egui::SidePanel::left("sidebar")
            .default_width(200.0)
            .show(ctx, |ui| {
                Sidebar::show(ui, &mut self.current_view);
            });

        egui::CentralPanel::default().show(ctx, |_ui| {
            match self.current_view {
                View::Dashboard => {
                    DashboardView::show(self, ctx);
                }
                View::Devices => {
                    DevicesView::show(self, ctx);
                }
                View::Automation => {
                    AutomationView::show(self, ctx);
                }
                View::AppAudio => {
                    AppAudioView::show(self, ctx);
                }
                View::History => {
                    HistoryView::show(self, ctx);
                }
                View::Settings => {
                    SettingsView::show(self, ctx);
                }
                View::HelpAbout => {
                    HelpAboutView::show(self, ctx);
                }
                View::SetupWizard => {
                    SetupWizard::show(self, ctx);
                }
            }
        });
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
