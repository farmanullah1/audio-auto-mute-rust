//! Dashboard view – shows protection status, earphone connection, battery
//! levels, battery history graph, and test audio controls.

use crate::ui::AudioGuardianApp;
use crate::{get_default_render_device, is_device_active};
use eframe::egui;

pub struct DashboardView;

impl DashboardView {
    pub fn show(app: &mut AudioGuardianApp, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Audio Guardian – Dashboard");
                ui.separator();

                let mut pause_action: Option<Option<std::time::Duration>> = None;
                let mut resume_action = false;
                let mut toggle_mute_action = false;
                let mut rescan_action = false;

                let mut mon = app.monitor.lock().unwrap();
                let is_paused = mon.is_paused();
                let pause_remaining = mon.pause_remaining();
                let quiet_active = mon.is_quiet_hours_active();
                let low_warnings: Vec<(String, u32)> = mon
                    .warned_low_battery
                    .iter()
                    .map(|(k, v)| (k.clone(), *v))
                    .collect();

                // Protection banner
                let armed = mon.was_earphone_active_or_default;
                let (banner_color, banner_text) = if is_paused {
                    let rem_text = match pause_remaining {
                        Some(rem) => format!(" ({} min left)", rem.as_secs().div_ceil(60)),
                        None => String::new(),
                    };
                    (
                        crate::ui::theme::WARNING_COLOR,
                        format!(
                            "PROTECTION PAUSED{} – Automatic mute/restore is suspended",
                            rem_text
                        ),
                    )
                } else if quiet_active {
                    (
                        crate::ui::theme::WARNING_COLOR,
                        "QUIET HOURS ACTIVE – Automatic mute is suppressed".to_string(),
                    )
                } else if armed {
                    (
                        crate::ui::theme::SUCCESS_COLOR,
                        "PROTECTION ARMED – Audio will mute on earphone disconnect".to_string(),
                    )
                } else {
                    (
                        crate::ui::theme::DANGER_COLOR,
                        "PROTECTION STANDBY – Waiting for earphones to connect".to_string(),
                    )
                };
                egui::Frame::default()
                    .fill(banner_color.linear_multiply(0.15))
                    .corner_radius(crate::ui::theme::RADIUS_MD)
                    .inner_margin(crate::ui::theme::SPACE_L)
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(banner_text)
                                .strong()
                                .color(banner_color),
                        );
                        ui.add_space(crate::ui::theme::SPACE_S);
                        ui.horizontal_wrapped(|ui| {
                            if is_paused {
                                if ui.button("Resume Protection").clicked() {
                                    resume_action = true;
                                }
                            } else {
                                if ui.button("Pause 15m").clicked() {
                                    pause_action =
                                        Some(Some(std::time::Duration::from_secs(15 * 60)));
                                }
                                if ui.button("Pause").clicked() {
                                    pause_action = Some(None);
                                }
                            }
                            let mute_label = match mon.is_default_muted() {
                                Some(true) => "Unmute Default Output",
                                _ => "Mute Default Output",
                            };
                            if ui.button(mute_label).clicked() {
                                toggle_mute_action = true;
                            }
                            if ui.button("Rescan Devices").clicked() {
                                rescan_action = true;
                            }
                        });
                    });

                if !low_warnings.is_empty() {
                    ui.add_space(crate::ui::theme::SPACE_S);
                    egui::Frame::default()
                        .fill(crate::ui::theme::WARNING_COLOR.linear_multiply(0.15))
                        .corner_radius(crate::ui::theme::RADIUS_MD)
                        .inner_margin(crate::ui::theme::SPACE_M)
                        .show(ui, |ui| {
                            let details: Vec<String> = low_warnings
                                .iter()
                                .map(|(label, pct)| format!("{}: {}%", label, pct))
                                .collect();
                            ui.colored_label(
                                crate::ui::theme::WARNING_COLOR,
                                format!("Low Battery Warning: {}", details.join(", ")),
                            );
                        });
                }

                if resume_action {
                    mon.resume_protection();
                } else if let Some(dur_opt) = pause_action {
                    match dur_opt {
                        Some(d) => mon.pause_for(d),
                        None => mon.pause_indefinitely(),
                    }
                }
                if toggle_mute_action {
                    let _ = mon.toggle_default_mute();
                }
                if rescan_action {
                    mon.rescan_devices();
                }

                ui.separator();

                // Connection status card
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Earphones");
                    let earphone_active = if let Some(ref id) = mon.tracked_earphone_id {
                        is_device_active(&mon.enumerator, id)
                    } else {
                        false
                    };
                    let conn_color = if earphone_active {
                        crate::ui::theme::SUCCESS_COLOR
                    } else {
                        crate::ui::theme::DANGER_COLOR
                    };
                    let conn_text = if earphone_active {
                        "Connected"
                    } else {
                        "Disconnected"
                    };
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

                    // Battery progress bars
                    ui.heading("Battery Levels");
                    if let Some(left) = mon.battery_info.left {
                        ui.horizontal(|ui| {
                            ui.label("Left:");
                            ui.add(
                                egui::ProgressBar::new(left as f32 / 100.0)
                                    .text(format!("{}%", left))
                                    .desired_width(200.0),
                            );
                        });
                    }
                    if let Some(right) = mon.battery_info.right {
                        ui.horizontal(|ui| {
                            ui.label("Right:");
                            ui.add(
                                egui::ProgressBar::new(right as f32 / 100.0)
                                    .text(format!("{}%", right))
                                    .desired_width(200.0),
                            );
                        });
                    }
                    if let Some(case) = mon.battery_info.case {
                        ui.horizontal(|ui| {
                            ui.label("Case:");
                            ui.add(
                                egui::ProgressBar::new(case as f32 / 100.0)
                                    .text(format!("{}%", case))
                                    .desired_width(200.0),
                            );
                        });
                    }
                    if mon.battery_info.left.is_none()
                        && mon.battery_info.right.is_none()
                        && mon.battery_info.case.is_none()
                        && let Some(overall) = mon.battery_info.overall
                    {
                        ui.horizontal(|ui| {
                            ui.label("Overall:");
                            ui.add(
                                egui::ProgressBar::new(overall as f32 / 100.0)
                                    .text(format!("{}%", overall))
                                    .desired_width(200.0),
                            );
                        });
                    }
                    if mon.battery_info.left.is_none()
                        && mon.battery_info.right.is_none()
                        && mon.battery_info.case.is_none()
                        && mon.battery_info.overall.is_none()
                    {
                        ui.label("Battery data not available");
                    }

                    // Charging status
                    ui.separator();
                    ui.heading("Charging");
                    if mon.battery_info.charging_left.is_some()
                        || mon.battery_info.charging_right.is_some()
                        || mon.battery_info.charging_case.is_some()
                        || mon.battery_info.charging_overall.is_some()
                    {
                        if let Some(c) = mon.battery_info.charging_left {
                            ui.label(format!("Left: {}", if c { "Yes" } else { "No" }));
                        }
                        if let Some(c) = mon.battery_info.charging_right {
                            ui.label(format!("Right: {}", if c { "Yes" } else { "No" }));
                        }
                        if let Some(c) = mon.battery_info.charging_case {
                            ui.label(format!("Case: {}", if c { "Yes" } else { "No" }));
                        }
                        if mon.battery_info.charging_overall.is_some()
                            && mon.battery_info.charging_left.is_none()
                            && mon.battery_info.charging_right.is_none()
                            && mon.battery_info.charging_case.is_none()
                            && let Some(c) = mon.battery_info.charging_overall
                        {
                            ui.label(format!("Overall: {}", if c { "Yes" } else { "No" }));
                        }
                    } else {
                        ui.label("Charging data not available");
                    }
                });

                // Battery history graph
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Battery History (last 100 samples)");
                    if mon.battery_history.is_empty() {
                        ui.label("No battery history yet. Connect earphones and wait for samples.");
                    } else {
                        use egui_plot::{Line, Plot, PlotPoints};
                        let points: PlotPoints = mon
                            .battery_history
                            .iter()
                            .map(|(x, y)| [(*x), (*y)])
                            .collect();
                        Plot::new("battery_history")
                            .view_aspect(2.0)
                            .include_y(0.0)
                            .include_y(100.0)
                            .show_x(true)
                            .show_y(true)
                            .x_axis_label("Time (sec)")
                            .y_axis_label("Battery (%)")
                            .show(ui, |plot_ui| {
                                plot_ui.line(Line::new(points).name("Battery %"));
                            });
                    }
                });

                ui.separator();

                // Default output card
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Default Output");
                    let (def_id, def_name) = get_default_render_device(&mon.enumerator);
                    let def_name = def_name.as_deref().unwrap_or("None");
                    let def_status = if def_id.is_some() {
                        "Active"
                    } else {
                        "Inactive"
                    };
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

                // Test audio button
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Test Audio Control");
                    ui.label("Test mute/unmute on the default playback device:");
                    if ui.button("Test Mute (2s)").clicked() {
                        // Test mute in a separate thread to avoid blocking UI
                        let _ = std::thread::spawn(move || {
                            use crate::audio::mute::run_test_mute;
                            run_test_mute();
                        });
                    }
                });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    if ui.button("Open Settings").clicked() {
                        app.current_view = crate::ui::app::View::Settings;
                    }
                });
            });
        });
    }
}
