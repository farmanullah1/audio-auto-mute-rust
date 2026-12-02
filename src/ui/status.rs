use crate::ui::AudioGuardianApp;
use crate::{get_default_render_device, is_device_active};
use crate::ui::View;
use eframe::egui;

pub struct StatusView;

impl StatusView {
    pub fn show(app: &mut AudioGuardianApp, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Audio Guardian - Status");
            ui.separator();

            let mon = app.monitor.lock().unwrap();

            // Connection status card
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.heading("Earphones");
                let earphone_active = if let Some(ref id) = mon.tracked_earphone_id {
                    is_device_active(&mon.enumerator, id)
                } else {
                    false
                };
                let conn_color = if earphone_active {
                    egui::Color32::from_rgb(76, 175, 80)
                } else {
                    egui::Color32::from_rgb(244, 67, 54)
                };
                let conn_text = if earphone_active { "Connected" } else { "Disconnected" };
                ui.horizontal(|ui| {
                    ui.colored_label(conn_color, format!("Connection: {}", conn_text));
                });
                ui.label(format!(
                    "Device: {}",
                    mon.tracked_earphone_name
                        .as_deref()
                        .unwrap_or("Auto-Detect")
                ));

                ui.separator();
                ui.label(format!("Left Earbud:      {}", mon.battery_info.format_percentage(mon.battery_info.left)));
                ui.label(format!("Right Earbud:     {}", mon.battery_info.format_percentage(mon.battery_info.right)));
                ui.label(format!("Charging Case:    {}", mon.battery_info.format_percentage(mon.battery_info.case)));
                if mon.battery_info.overall.is_some()
                    || (mon.battery_info.left.is_none()
                        && mon.battery_info.right.is_none()
                        && mon.battery_info.case.is_none())
                {
                    ui.label(format!(
                        "Overall Battery:  {}",
                        mon.battery_info.format_percentage(mon.battery_info.overall)
                    ));
                }
            });

            ui.separator();

            // Default output card
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.heading("Default Output");
                let (def_id, def_name) = get_default_render_device(&mon.enumerator);
                let def_name = def_name.as_deref().unwrap_or("None");
                let def_status = if def_id.is_some() { "Active" } else { "Inactive" };
                ui.label(format!("Device: {}", def_name));
                ui.label(format!("Status: {}", def_status));
            });

            ui.separator();

            // Protection status card
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.heading("Audio Protection");
                ui.label(format!(
                    "Status: {}",
                    if mon.was_earphone_active_or_default {
                        "Armed"
                    } else {
                        "Standby"
                    }
                ));
                ui.label(format!(
                    "Mute-on-disconnect: {}",
                    if mon.mute_new_default_only {
                        "Enabled"
                    } else {
                        "Disabled"
                    }
                ));
                ui.label(format!(
                    "Desktop Notification: {}",
                    if mon.notify_on_disconnect {
                        "Enabled"
                    } else {
                        "Disabled"
                    }
                ));
                ui.label(format!(
                    "Safe Volume Cap: {}",
                    mon.safe_volume_cap
                        .map(|c| format!("{}%", c))
                        .unwrap_or_else(|| "Disabled".to_string())
                ));
            });

            ui.separator();

            // Battery monitor card
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.heading("Battery Monitor");
                ui.label(format!(
                    "Status: {}",
                    if mon.battery_monitoring_enabled {
                        "Active"
                    } else {
                        "Disabled"
                    }
                ));
                ui.label(format!(
                    "Refresh interval: {} seconds",
                    mon.battery_check_interval_secs as u32
                ));
            });

            ui.separator();

            // Raw status display
            ui.collapsing("Raw Status Output", |ui| {
                ui.code(&mon.format_status_display());
            });

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                if ui.button("Open Settings").clicked() {
                    app.current_view = View::Settings;
                }
            });
        });
    }
}
