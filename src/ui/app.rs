use crate::audio::AudioAutoMuteMonitor;
use crate::cli::Cli;
use crate::config::Config;
use crate::notifications::show_desktop_notification;
use crate::ui::sidebar::Sidebar;
use crate::ui::theme::apply_theme;
use crate::ui::tray::{TrayCommand, TrayManager};
use crate::ui::views::{
    AppAudioView, AutomationView, DashboardView, DevicesView, HelpAboutView, HistoryView,
    SettingsView, SetupWizard,
};
use eframe::egui;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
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
    pub tray: Option<TrayManager>,
    pub tray_rx: Option<Receiver<TrayCommand>>,
    pub window_visible: bool,
    pub shown_tray_notice: bool,
    pub quitting: bool,
    pub shutdown: Arc<AtomicBool>,
}

impl AudioGuardianApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        config: Arc<Mutex<Config>>,
        monitor: Arc<Mutex<AudioAutoMuteMonitor>>,
        cli: Cli,
        shutdown: Arc<AtomicBool>,
    ) -> Self {
        let theme = config.lock().unwrap().theme.clone();
        apply_theme(&cc.egui_ctx, &theme);

        let (tray, tray_rx) = match TrayManager::new(Some(cc.egui_ctx.clone())) {
            Ok((t, rx)) => (Some(t), Some(rx)),
            Err(e) => {
                crate::logger::warn(&format!("System tray unavailable: {}", e));
                (None, None)
            }
        };

        let start_view = if config.lock().unwrap().earphone_device_id.is_some() {
            View::Dashboard
        } else {
            View::SetupWizard
        };

        Self {
            config,
            monitor,
            cli,
            current_view: start_view,
            last_update: Instant::now(),
            hotkey_pending: false,
            tray,
            tray_rx,
            window_visible: true,
            shown_tray_notice: false,
            quitting: false,
            shutdown,
        }
    }

    fn show_window(&mut self, ctx: &egui::Context) {
        self.window_visible = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        self.window_visible = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        if !self.shown_tray_notice {
            self.shown_tray_notice = true;
            show_desktop_notification(
                "Audio Guardian",
                "Audio Guardian is still running in the system tray.",
            );
        }
    }

    fn request_quit(&mut self, ctx: &egui::Context) {
        self.quitting = true;
        self.shutdown.store(true, Ordering::SeqCst);
        self.tray.take();
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn handle_tray_commands(&mut self, ctx: &egui::Context) {
        let commands: Vec<TrayCommand> = if let Some(ref rx) = self.tray_rx {
            rx.try_iter().collect()
        } else {
            Vec::new()
        };

        for cmd in commands {
            match cmd {
                TrayCommand::OpenWindow => {
                    self.show_window(ctx);
                }
                TrayCommand::ToggleWindow => {
                    if self.window_visible {
                        self.hide_to_tray(ctx);
                    } else {
                        self.show_window(ctx);
                    }
                }
                TrayCommand::TogglePause => {
                    if let Ok(mut mon) = self.monitor.lock() {
                        if mon.is_paused() {
                            mon.resume_protection();
                        } else {
                            mon.pause_indefinitely();
                        }
                    }
                }
                TrayCommand::ToggleMute => {
                    if let Ok(mut mon) = self.monitor.lock()
                        && let Err(e) = mon.toggle_default_mute()
                    {
                        crate::logger::warn(&format!("Tray mute toggle failed: {}", e));
                    }
                }
                TrayCommand::RescanDevices => {
                    if let Ok(mut mon) = self.monitor.lock() {
                        mon.rescan_devices();
                    }
                }
                TrayCommand::OpenSettings => {
                    self.current_view = View::Settings;
                    self.show_window(ctx);
                }
                TrayCommand::Quit => {
                    self.request_quit(ctx);
                }
            }
        }
    }
}

impl eframe::App for AudioGuardianApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_tray_commands(ctx);

        // Handle close-to-tray and minimize-to-tray
        let (close_to_tray, minimize_to_tray) = {
            let cfg = self.config.lock().unwrap();
            (cfg.close_to_tray, cfg.minimize_to_tray)
        };

        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting && close_to_tray {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.hide_to_tray(ctx);
        }

        if minimize_to_tray
            && self.window_visible
            && ctx.input(|i| i.viewport().minimized == Some(true))
        {
            self.hide_to_tray(ctx);
        }

        // Update tray state and schedule periodic repaint
        if self.last_update.elapsed().as_millis() > 500 {
            if let Ok(mut mon) = self.monitor.lock() {
                let armed = mon.was_earphone_active_or_default;
                let paused = mon.is_paused();
                let muted = mon.is_default_muted();
                let dev_name = mon.tracked_earphone_name.clone();
                if let Some(ref mut tray) = self.tray {
                    tray.update_state(armed, paused, muted, dev_name.as_deref());
                }
            }
            self.last_update = Instant::now();
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }

        // Sidebar + main content layout
        let mut quit_from_sidebar = false;
        egui::SidePanel::left("sidebar")
            .default_width(200.0)
            .show(ctx, |ui| {
                quit_from_sidebar = Sidebar::show(ui, &mut self.current_view);
            });
        if quit_from_sidebar {
            self.request_quit(ctx);
        }

        egui::CentralPanel::default().show(ctx, |_ui| match self.current_view {
            View::Dashboard => DashboardView::show(self, ctx),
            View::Devices => DevicesView::show(self, ctx),
            View::Automation => AutomationView::show(self, ctx),
            View::AppAudio => AppAudioView::show(self, ctx),
            View::History => HistoryView::show(self, ctx),
            View::Settings => SettingsView::show(self, ctx),
            View::HelpAbout => HelpAboutView::show(self, ctx),
            View::SetupWizard => SetupWizard::show(self, ctx),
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
