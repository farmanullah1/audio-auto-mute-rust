use crate::ui::AudioGuardianApp;
use crate::ui::View;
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
            drop(config);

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
                    ui.end_row();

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
                    ui.label("Cap speaker volume when muting to prevent loud bursts.");
                    ui.end_row();

                    // Low battery threshold
                    ui.label("Low Battery Threshold (%):");
                    let mut threshold = low_battery_threshold;
                    if ui.add(egui::DragValue::new(&mut threshold).range(0..=100)).changed() {
                        app.config.lock().unwrap().low_battery_threshold = threshold;
                    }
                    ui.end_row();

                    // Battery check interval
                    ui.label("Battery Check Interval (secs):");
                    let mut interval = battery_check_interval_secs;
                    if ui.add(egui::DragValue::new(&mut interval).range(1.0..=3600.0)).changed() {
                        app.config.lock().unwrap().battery_check_interval_secs = interval;
                    }
                    ui.end_row();

                    // Battery monitoring enabled
                    ui.label("Battery Monitoring:");
                    let mut batt_enabled = battery_monitoring_enabled;
                    if ui.checkbox(&mut batt_enabled, "").changed() {
                        app.config.lock().unwrap().battery_monitoring_enabled = batt_enabled;
                    }
                    ui.end_row();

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

                    ui.end_row();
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
