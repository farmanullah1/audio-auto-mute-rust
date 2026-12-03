use crate::ui::AudioGuardianApp;
use crate::ui::View;
use crate::logger;
use eframe::egui;
use tracing::error;

pub struct SettingsView;

impl SettingsView {
    pub fn show(app: &mut AudioGuardianApp, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Audio Guardian - Settings");
            ui.separator();

            let config = app.config.lock().unwrap();
            let earphone_device_name = config.earphone_device_name.clone().unwrap_or_default();
            let earphone_device_id = config.earphone_device_id.clone().unwrap_or_default();
            let mute_new_default_only = config.mute_new_default_only;
            let mute_all_non_earphone_outputs = config.mute_all_non_earphone_outputs;
            let restore_on_earphone_reconnect = config.restore_on_earphone_reconnect;
            let pause_media_on_disconnect = config.pause_media_on_disconnect;
            let notify_on_disconnect = config.notify_on_disconnect;
            let safe_volume_cap = config.safe_volume_cap.unwrap_or(0);
            let low_battery_threshold = config.low_battery_threshold;
            let battery_check_interval_secs = config.battery_check_interval_secs;
            let battery_monitoring_enabled = config.battery_monitoring_enabled;
            let log_level = config.log_level.clone();
            let low_battery_warning_enabled = config.low_battery_warning_enabled;
            let start_on_boot = config.start_on_boot;
            let quiet_hours_enabled = config.quiet_hours_enabled;
            let quiet_hours_start = config.quiet_hours_start.clone();
            let quiet_hours_end = config.quiet_hours_end.clone();
            let app_specific_mute_enabled = config.app_specific_mute_enabled;
            let app_mute_processes = config.app_mute_processes.join(", ");
            drop(config);

            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("settings_grid")
                    .num_columns(2)
                    .spacing([20.0, 10.0])
                    .show(ui, |ui| {
                        // Earphone device name
                        ui.label("Earphone Device Name:");
                        let mut name = earphone_device_name.clone();
                        if ui.text_edit_singleline(&mut name).changed() {
                            let mut cfg = app.config.lock().unwrap();
                            cfg.earphone_device_name = if name.is_empty() {
                                None
                            } else {
                                Some(name.clone())
                            };
                        }
                        ui.label(egui::RichText::from("Friendly name of your wireless earphones (for display only)").small().weak());
                        ui.end_row();

                        // Earphone device ID
                        ui.label("Earphone Device ID:");
                        let mut id = earphone_device_id.clone();
                        if ui.text_edit_singleline(&mut id).changed() {
                            let mut cfg = app.config.lock().unwrap();
                            cfg.earphone_device_id = if id.is_empty() {
                                None
                            } else {
                                Some(id.clone())
                            };
                        }
                        ui.label(egui::RichText::from("Endpoint ID from --list-devices (optional, exact match)").small().weak());
                        ui.end_row();

                        // Low battery warning
                        ui.label("Low Battery Warning:");
                        let mut batt_warn = low_battery_warning_enabled;
                        if ui.checkbox(&mut batt_warn, "").changed() {
                            app.config.lock().unwrap().low_battery_warning_enabled = batt_warn;
                        }
                        ui.label("Show warnings when earphone battery drops below threshold.");
                        ui.end_row();

                        // Low battery threshold
                        ui.label("Low Battery Threshold (%):");
                        let mut threshold = low_battery_threshold;
                        if ui.add(egui::DragValue::new(&mut threshold).range(0..=100)).changed() {
                            app.config.lock().unwrap().low_battery_threshold = threshold;
                        }
                        ui.label("Battery percentage at which to warn about low battery.");
                        ui.end_row();

                        // Battery monitoring
                        ui.label("Battery Monitoring:");
                        let mut batt_enabled = battery_monitoring_enabled;
                        if ui.checkbox(&mut batt_enabled, "").changed() {
                            app.config.lock().unwrap().battery_monitoring_enabled = batt_enabled;
                        }
                        ui.label("Continuously monitor earphone battery levels.");
                        ui.end_row();

                        // Battery check interval
                        ui.label("Battery Check Interval (secs):");
                        let mut interval = battery_check_interval_secs;
                        if ui.add(egui::DragValue::new(&mut interval).range(1.0..=3600.0)).changed() {
                            app.config.lock().unwrap().battery_check_interval_secs = interval;
                        }
                        ui.label("How often to check earphone battery levels.");
                        ui.end_row();

                        ui.separator();

                        // App-specific mute
                        ui.label("App-Specific Mute:");
                        let mut app_mute_enabled = app_specific_mute_enabled;
                        if ui.checkbox(&mut app_mute_enabled, "").changed() {
                            app.config.lock().unwrap().app_specific_mute_enabled = app_mute_enabled;
                        }
                        ui.label("Mute specific processes (by name) when earphones disconnect.");
                        ui.end_row();

                        ui.label("Process Names (comma-separated):");
                        let mut processes = app_mute_processes.clone();
                        if ui.text_edit_singleline(&mut processes).changed() {
                            let new_list: Vec<String> = processes
                                .split(',')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect();
                            app.config.lock().unwrap().app_mute_processes = new_list;
                        }
                        ui.label("Enter process names like chrome.exe, spotify.exe, discord.exe");
                        ui.end_row();

                        ui.separator();

                        // Mute new default only
                        ui.label("Mute New Default Only:");
                        let mut mute_new = mute_new_default_only;
                        if ui.checkbox(&mut mute_new, "").changed() {
                            app.config.lock().unwrap().mute_new_default_only = mute_new;
                        }
                        ui.label("Mute only the new default output device when earphones disconnect.");
                        ui.end_row();

                        // Mute all non-earphone outputs
                        ui.label("Mute All Non-Earphone Outputs:");
                        let mut mute_all = mute_all_non_earphone_outputs;
                        if ui.checkbox(&mut mute_all, "").changed() {
                            app.config.lock().unwrap().mute_all_non_earphone_outputs = mute_all;
                        }
                        ui.label("Mute all active playback endpoints (except earphones) on disconnect.");
                        ui.end_row();

                        // Restore on reconnect
                        ui.label("Restore on Earphone Reconnect:");
                        let mut restore = restore_on_earphone_reconnect;
                        if ui.checkbox(&mut restore, "").changed() {
                            app.config.lock().unwrap().restore_on_earphone_reconnect = restore;
                        }
                        ui.label("Restore previous mute state when earphones reconnect.");
                        ui.end_row();

                        // Pause media
                        ui.label("Pause Media on Disconnect:");
                        let mut pause = pause_media_on_disconnect;
                        if ui.checkbox(&mut pause, "").changed() {
                            app.config.lock().unwrap().pause_media_on_disconnect = pause;
                        }
                        ui.label("Send Play/Pause media key when earphones disconnect.");
                        ui.end_row();

                        // Desktop notifications
                        ui.label("Desktop Notifications:");
                        let mut notify = notify_on_disconnect;
                        if ui.checkbox(&mut notify, "").changed() {
                            app.config.lock().unwrap().notify_on_disconnect = notify;
                        }
                        ui.label("Show Windows toast notifications on disconnect.");
                        ui.end_row();

                        // Safe volume cap
                        ui.label("Safe Volume Cap (%):");
                        let mut safe_vol = safe_volume_cap;
                        if ui.add(egui::DragValue::new(&mut safe_vol).range(0..=100)).changed() {
                            let mut cfg = app.config.lock().unwrap();
                            cfg.safe_volume_cap = if safe_vol == 0 { None } else { Some(safe_vol) };
                        }
                        ui.label("Cap speaker volume when muting to prevent loud bursts if accidentally unmuted.");
                        ui.end_row();

                        ui.separator();

                        // Log level
                        ui.label("Log Level:");
                        let mut log_level_local = log_level.clone();
                        egui::ComboBox::new("log_level", "")
                            .selected_text(&log_level_local)
                            .show_ui(ui, |ui| {
                                for level in &["DEBUG", "INFO", "WARNING", "ERROR"] {
                                    ui.selectable_value(&mut log_level_local, level.to_string(), *level);
                                }
                            });
                        if log_level_local != log_level {
                            app.config.lock().unwrap().log_level = log_level_local;
                        }
                        ui.label("Verbosity of console and file log output.");
                        ui.end_row();

                        // Start on boot
                        ui.label("Start on Windows Boot:");
                        let mut boot = start_on_boot;
                        if ui.checkbox(&mut boot, "").changed() {
                            let result = if boot {
                                crate::config::Config::enable_start_on_boot()
                            } else {
                                crate::config::Config::disable_start_on_boot()
                            };
                            if let Err(e) = result {
                                error!("Failed to update startup setting: {}", e);
                            } else {
                                app.config.lock().unwrap().start_on_boot = boot;
                            }
                        }
                        ui.label("Launch Audio Guardian automatically when Windows starts.");
                        ui.end_row();

                        ui.separator();

                        // Quiet hours
                        ui.label("Quiet Hours:");
                        let mut quiet_enabled = quiet_hours_enabled;
                        if ui.checkbox(&mut quiet_enabled, "").changed() {
                            app.config.lock().unwrap().quiet_hours_enabled = quiet_enabled;
                        }
                        ui.label("Disable auto-mute during scheduled quiet hours.");
                        ui.end_row();

                        ui.label("Quiet Hours Start (HH:MM):");
                        let mut quiet_start = quiet_hours_start.clone();
                        if ui.text_edit_singleline(&mut quiet_start).changed() {
                            app.config.lock().unwrap().quiet_hours_start = quiet_start.clone();
                        }
                        ui.label("Start time for quiet hours (24-hour format).");
                        ui.end_row();

                        ui.label("Quiet Hours End (HH:MM):");
                        let mut quiet_end = quiet_hours_end.clone();
                        if ui.text_edit_singleline(&mut quiet_end).changed() {
                            app.config.lock().unwrap().quiet_hours_end = quiet_end.clone();
                        }
                        ui.label("End time for quiet hours (24-hour format).");
                        ui.end_row();
                    });
                });

                ui.separator();

                // Auto-Updater section
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Auto-Updater");
                    ui.label(format!("Current version: {}", env!("CARGO_PKG_VERSION")));
                    if ui.button("Check for Updates").clicked() {
                        let version = env!("CARGO_PKG_VERSION").to_string();
                        let _ = std::thread::spawn(move || {
                            if let Some(info) = crate::updater::check_and_notify(&version) {
                                logger::info(&format!(
                                    "Update available: {} -> {}",
                                    version, info.latest_version
                                ));
                            }
                        });
                    }
                    ui.label("Checks GitHub releases for a newer version.");
                });

            ui.separator();

            if ui.button("Save Configuration").clicked() {
                if let Err(e) = app.config.lock().unwrap().save() {
                    error!("Failed to save config: {}", e);
                } else {
                    ui.colored_label(egui::Color32::from_rgb(76, 175, 80), "Configuration saved!");
                }
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                if ui.button("Back to Status").clicked() {
                    app.current_view = View::Status;
                }
            });
        });
    }
}
