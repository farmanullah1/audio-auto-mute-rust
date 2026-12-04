//! Setup wizard view – first-run setup for detecting earphones and
//! guiding the user through initial configuration.

use crate::audio::devices::discover_tracked_earphone;
use crate::ui::AudioGuardianApp;
use eframe::egui;

pub struct SetupWizard;

impl SetupWizard {
    pub fn show(app: &mut AudioGuardianApp, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Setup Wizard");
            ui.separator();

            ui.label(
                "Welcome to Audio Guardian! Let's set up your wireless earphones \
                for automatic audio muting.",
            );
            ui.separator();

            // Step 1: Detect earphones
            ui.heading("Step 1: Detect Earphones");
            ui.label(
                "We'll scan for your wireless earphones. Make sure they're \
                connected and powered on.",
            );

            if ui.button("Detect Earphones").clicked() {
                let mon = app.monitor.lock().unwrap();
                let (id, name) = discover_tracked_earphone(
                    &mon.enumerator,
                    mon.target_earphone_name.as_deref(),
                    mon.target_earphone_id.as_deref(),
                );
                drop(mon);

                let mut m = app.monitor.lock().unwrap();
                m.tracked_earphone_id = id.clone();
                m.tracked_earphone_name = name.clone();

                // Also save to config
                let mut cfg = app.config.lock().unwrap();
                cfg.earphone_device_id = id.clone();
                cfg.earphone_device_name = name.clone();
                let _ = cfg.save();
            }

            let mon = app.monitor.lock().unwrap();
            if let Some(id) = &mon.tracked_earphone_id {
                let name = mon.tracked_earphone_name.as_deref().unwrap_or("Unknown");
                ui.colored_label(
                    crate::ui::theme::SUCCESS_COLOR,
                    format!("Detected: {} ({})", name, id),
                );
            } else {
                ui.colored_label(
                    crate::ui::theme::WARNING_COLOR,
                    "No earphones detected yet. Click 'Detect Earphones' to scan.",
                );
            }

            ui.separator();

            // Step 2: Confirm settings
            ui.heading("Step 2: Confirm Settings");
            ui.label("Review your settings below:");

            let config = app.config.lock().unwrap();
            ui.label(format!(
                "Earphone Device ID: {}",
                config.earphone_device_id.clone().unwrap_or_default()
            ));
            ui.label(format!(
                "Earphone Device Name: {}",
                config.earphone_device_name.clone().unwrap_or_default()
            ));
            ui.label(format!(
                "Low Battery Threshold: {}%",
                config.low_battery_threshold
            ));
            ui.label(format!(
                "Battery Check Interval: {} secs",
                config.battery_check_interval_secs
            ));
            ui.label(format!(
                "Desktop Notifications: {}",
                config.notify_on_disconnect
            ));
            ui.label(format!(
                "Auto-Mute New Default: {}",
                config.mute_new_default_only
            ));
            drop(config);

            ui.separator();

            // Step 3: Finish
            ui.heading("Step 3: Finish");
            ui.label(
                "You're all set! Audio Guardian will now monitor your earphones \
                and automatically mute audio when they disconnect.",
            );

            if ui.button("Finish Setup").clicked() {
                // Mark setup as complete - we'll track this in config
                let cfg = app.config.lock().unwrap();
                // For now, just switch to dashboard
                drop(cfg);
                app.current_view = crate::ui::app::View::Dashboard;
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                if ui.button("Skip Setup").clicked() {
                    app.current_view = crate::ui::app::View::Dashboard;
                }
            });
        });
    }
}
