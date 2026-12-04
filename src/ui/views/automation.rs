//! Automation view – readable automation summary, pause/override controls,
//! quiet hours with inline validation, low-battery alerts, and charging rules.

use crate::config::{is_quiet_hours, is_valid_time_format};
use crate::ui::AudioGuardianApp;
use crate::ui::theme::{DANGER_COLOR, MUTED_COLOR, SUCCESS_COLOR, WARNING_COLOR};
use eframe::egui;
use std::time::Duration;

pub struct AutomationView;

impl AutomationView {
    pub fn show(app: &mut AudioGuardianApp, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Automation Rules");
                ui.separator();

                // Read snapshot of config and monitor state
                let (
                    mute_default,
                    mute_all,
                    restore_on_reconnect,
                    pause_media,
                    notify_disconnect,
                    quiet_enabled,
                    quiet_start,
                    quiet_end,
                    low_threshold,
                    low_warn_enabled,
                    auto_unmute_charging,
                ) = {
                    let cfg = app.config.lock().unwrap();
                    (
                        cfg.mute_new_default_only,
                        cfg.mute_all_non_earphone_outputs,
                        cfg.restore_on_earphone_reconnect,
                        cfg.pause_media_on_disconnect,
                        cfg.notify_on_disconnect,
                        cfg.quiet_hours_enabled,
                        cfg.quiet_hours_start.clone(),
                        cfg.quiet_hours_end.clone(),
                        cfg.low_battery_threshold,
                        cfg.low_battery_warning_enabled,
                        cfg.auto_unmute_on_charging,
                    )
                };

                let (is_paused, pause_remaining) = {
                    let mut mon = app.monitor.lock().unwrap();
                    (mon.is_paused(), mon.pause_remaining())
                };

                // 1. Readable Automation Summary
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Automation Summary");
                    let mute_scope = if mute_all {
                        "all non-earphone outputs"
                    } else if mute_default {
                        "the new default output"
                    } else {
                        "no audio outputs (monitoring only)"
                    };
                    ui.label(format!(
                        "• On disconnect: Mute {}{}{}",
                        mute_scope,
                        if pause_media { ", pause media" } else { "" },
                        if notify_disconnect {
                            ", show notification"
                        } else {
                            ""
                        }
                    ));
                    ui.label(format!(
                        "• On reconnect: {}",
                        if restore_on_reconnect {
                            "Restore Audio Guardian-muted outputs (preserving manual changes)"
                        } else {
                            "Keep outputs as-is (manual unmute)"
                        }
                    ));
                    ui.label(format!(
                        "• On Bluetooth charging: {}",
                        if auto_unmute_charging {
                            "Restore Audio Guardian-muted outputs when earphones/case charge in standby"
                        } else {
                            "Disabled"
                        }
                    ));
                });

                ui.separator();

                // 2. Manual Override / Pause Controls
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Manual Override");
                    if is_paused {
                        let status_msg = match pause_remaining {
                            Some(rem) => {
                                let mins = rem.as_secs().div_ceil(60);
                                format!("Protection is PAUSED ({} min remaining)", mins)
                            }
                            None => "Protection is PAUSED until resumed".to_string(),
                        };
                        ui.colored_label(WARNING_COLOR, status_msg);
                        if ui.button("Resume Automatic Protection").clicked() {
                            app.monitor.lock().unwrap().resume_protection();
                        }
                    } else {
                        ui.colored_label(SUCCESS_COLOR, "Automatic protection is ACTIVE");
                        ui.horizontal(|ui| {
                            if ui.button("Pause 15 min").clicked() {
                                app.monitor
                                    .lock()
                                    .unwrap()
                                    .pause_for(Duration::from_secs(15 * 60));
                            }
                            if ui.button("Pause 1 hour").clicked() {
                                app.monitor
                                    .lock()
                                    .unwrap()
                                    .pause_for(Duration::from_secs(60 * 60));
                            }
                            if ui.button("Pause until resumed").clicked() {
                                app.monitor.lock().unwrap().pause_indefinitely();
                            }
                        });
                    }
                });

                ui.separator();

                // 3. Quiet Hours with inline validation
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Quiet Hours");
                    ui.label("Suppress automatic mute/unmute during scheduled hours.");

                    let mut enabled = quiet_enabled;
                    if ui.checkbox(&mut enabled, "Enable Quiet Hours").changed() {
                        let mut cfg = app.config.lock().unwrap();
                        cfg.quiet_hours_enabled = enabled;
                        let _ = cfg.save();
                    }

                    let mut start = quiet_start.clone();
                    let mut end = quiet_end.clone();
                    ui.horizontal(|ui| {
                        ui.label("Start (HH:MM):");
                        let start_resp = ui.text_edit_singleline(&mut start);
                        ui.label("End (HH:MM):");
                        let end_resp = ui.text_edit_singleline(&mut end);

                        if start_resp.changed() || end_resp.changed() {
                            let mut cfg = app.config.lock().unwrap();
                            cfg.quiet_hours_start = start.clone();
                            cfg.quiet_hours_end = end.clone();
                            if is_valid_time_format(&start) && is_valid_time_format(&end) {
                                let _ = cfg.save();
                            }
                        }
                    });

                    let start_valid = is_valid_time_format(&start);
                    let end_valid = is_valid_time_format(&end);
                    if !start_valid || !end_valid {
                        ui.colored_label(
                            DANGER_COLOR,
                            "Invalid time format. Use 24-hour HH:MM (e.g., 22:00 to 07:00).",
                        );
                    } else if enabled {
                        let active = is_quiet_hours(&start, &end);
                        if active {
                            ui.colored_label(
                                WARNING_COLOR,
                                "Quiet hours are currently ACTIVE (auto-mute suppressed).",
                            );
                        } else {
                            ui.colored_label(
                                MUTED_COLOR,
                                "Quiet hours enabled; currently outside quiet window.",
                            );
                        }
                    }
                });

                ui.separator();

                // 4. Low Battery Threshold
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Low Battery Alerts");

                    let mut warn = low_warn_enabled;
                    if ui
                        .checkbox(&mut warn, "Enable Low Battery Desktop Notifications")
                        .changed()
                    {
                        {
                            let mut cfg = app.config.lock().unwrap();
                            cfg.low_battery_warning_enabled = warn;
                            let _ = cfg.save();
                        }
                        app.monitor.lock().unwrap().low_battery_warning_enabled = warn;
                    }

                    ui.horizontal(|ui| {
                        ui.label("Alert threshold (%):");
                        let mut val = low_threshold;
                        if ui
                            .add(egui::DragValue::new(&mut val).range(5..=95).suffix("%"))
                            .changed()
                        {
                            {
                                let mut cfg = app.config.lock().unwrap();
                                cfg.low_battery_threshold = val;
                                let _ = cfg.save();
                            }
                            app.monitor.lock().unwrap().low_battery_threshold = val;
                        }
                    });

                    ui.label(
                        egui::RichText::from(
                            "Triggers a desktop notification and dashboard alert when battery drops to or below this level.",
                        )
                        .small()
                        .color(MUTED_COLOR),
                    );
                });

                ui.separator();

                // 5. Charging Awareness
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Charging Awareness");
                    let mut charging_rule = auto_unmute_charging;
                    if ui
                        .checkbox(
                            &mut charging_rule,
                            "Auto-unmute Audio Guardian-muted outputs when earphones/case start charging",
                        )
                        .changed()
                    {
                        let mut cfg = app.config.lock().unwrap();
                        cfg.auto_unmute_on_charging = charging_rule;
                        let _ = cfg.save();
                    }
                    ui.label(
                        egui::RichText::from(
                            "Uses the Bluetooth device's Windows charging property (not laptop AC power). Only restores endpoints that Audio Guardian muted.",
                        )
                        .small()
                        .color(MUTED_COLOR),
                    );
                });
            });
        });
    }
}
