//! Help & About view – version info, privacy statement, diagnostics, and sanitized support bundle.

use crate::config::Config;
use crate::diagnostics::{collect_diagnostics, format_sanitized_bundle};
use crate::notifications::show_desktop_notification;
use crate::ui::AudioGuardianApp;
use crate::ui::app::View;
use crate::ui::theme::{MUTED_COLOR, SUCCESS_COLOR, WARNING_COLOR};
use eframe::egui;

pub struct HelpAboutView;

impl HelpAboutView {
    pub fn show(app: &mut AudioGuardianApp, ctx: &egui::Context) {
        let notice_id = egui::Id::new("help_about_notice");
        let mut notice = ctx
            .data_mut(|d| d.get_temp::<Option<String>>(notice_id))
            .unwrap_or(None);

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Help, Diagnostics & About");
                ui.separator();

                // App Info
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Audio Guardian Rust");
                    ui.label(format!(
                        "Version {} ({})",
                        env!("CARGO_PKG_VERSION"),
                        std::env::consts::ARCH
                    ));
                    ui.label("License: MIT");
                    ui.label("Repository: https://github.com/farmanullah1/audio-auto-mute-rust");
                });

                ui.separator();

                // Privacy Statement
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Privacy & Local-First Design");
                    ui.label(
                        "• All configuration, event history, and logs stay locally on this PC.\n\
                         • No telemetry, analytics, or cloud accounts are used.\n\
                         • The only network request is an optional update check against GitHub Releases.",
                    );
                });

                ui.separator();

                // Live Diagnostics & Capability Report
                let report = {
                    let cfg = app.config.lock().unwrap();
                    let mon = app.monitor.lock().unwrap();
                    collect_diagnostics(&cfg, &mon)
                };

                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("System Diagnostics");
                    ui.label(format!(
                        "Playback endpoints detected: {}",
                        report.endpoint_count
                    ));
                    ui.colored_label(
                        if report.default_output_available {
                            SUCCESS_COLOR
                        } else {
                            WARNING_COLOR
                        },
                        format!(
                            "Default output: {}",
                            if report.default_output_available {
                                "Available"
                            } else {
                                "Not found"
                            }
                        ),
                    );
                    ui.colored_label(
                        if report.tracked_earphone_active {
                            SUCCESS_COLOR
                        } else {
                            MUTED_COLOR
                        },
                        format!(
                            "Tracked earphone: {}",
                            if report.tracked_earphone_active {
                                "Connected / Active"
                            } else if report.tracked_earphone_configured {
                                "Configured (currently disconnected)"
                            } else {
                                "Not configured"
                            }
                        ),
                    );
                    ui.label(format!(
                        "Battery telemetry: {}",
                        if report.battery_data_available {
                            &report.battery_summary
                        } else {
                            "Not exposed by Windows for current device"
                        }
                    ));
                    ui.label(format!("Config folder: {}", Config::config_dir().display()));

                    ui.add_space(crate::ui::theme::SPACE_S);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Copy Sanitized Support Bundle").clicked() {
                            let bundle = format_sanitized_bundle(&report);
                            ctx.copy_text(bundle);
                            notice = Some(
                                "Copied sanitized diagnostics (device IDs & user paths redacted)."
                                    .to_string(),
                            );
                        }
                        if ui.button("Test Notification").clicked() {
                            show_desktop_notification(
                                "Audio Guardian — Diagnostics",
                                "Desktop notifications are working.",
                            );
                            notice = Some("Sent test desktop notification.".to_string());
                        }
                        if ui.button("Open Config & Log Folder").clicked() {
                            let dir = Config::config_dir();
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = std::process::Command::new("explorer").arg(dir).spawn();
                        }
                        if ui.button("Reopen Setup Wizard").clicked() {
                            app.current_view = View::SetupWizard;
                        }
                    });

                    if let Some(ref msg) = notice {
                        ui.colored_label(SUCCESS_COLOR, msg);
                    }
                });

                ui.separator();

                // Troubleshooting
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Troubleshooting & Known Limitations");
                    ui.label(
                        "• Some Bluetooth earphones do not expose battery levels or separate left/right/case telemetry to Windows.\n\
                         • Use --list-devices, --test-mute, or --battery from CLI for low-level checks.\n\
                         • Log files rotate automatically at 5 MB (up to 3 backups).",
                    );
                });
            });
        });

        ctx.data_mut(|d| d.insert_temp(notice_id, notice));
    }
}
