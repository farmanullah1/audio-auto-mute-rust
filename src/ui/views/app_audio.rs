//! App Audio view – live audio session viewer and per-app mute rule editor.

use crate::audio::session_mute::{AudioSessionInfo, list_audio_sessions};
use crate::ui::AudioGuardianApp;
use crate::ui::theme::{MUTED_COLOR, SUCCESS_COLOR, WARNING_COLOR};
use eframe::egui;

pub struct AppAudioView;

impl AppAudioView {
    pub fn show(app: &mut AudioGuardianApp, ctx: &egui::Context) {
        let input_id = egui::Id::new("app_audio_new_process");
        let mut new_proc = ctx
            .data_mut(|d| d.get_temp::<String>(input_id))
            .unwrap_or_default();

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("App-Specific Audio Rules");
                ui.separator();

                ui.label(
                    "Mute specific applications when earphones disconnect and unmute them on reconnect. \
                     App-specific mute runs independently of endpoint mute.",
                );
                ui.separator();

                let (mut enabled, mut rules) = {
                    let cfg = app.config.lock().unwrap();
                    (cfg.app_specific_mute_enabled, cfg.app_mute_processes.clone())
                };

                if ui.checkbox(&mut enabled, "Enable App-Specific Mute").changed() {
                    {
                        let mut cfg = app.config.lock().unwrap();
                        cfg.app_specific_mute_enabled = enabled;
                        let _ = cfg.save();
                    }
                    app.monitor.lock().unwrap().app_specific_mute_enabled = enabled;
                }

                ui.separator();

                // Live Audio Sessions
                let sessions: Result<Vec<AudioSessionInfo>, String> = {
                    let mon = app.monitor.lock().unwrap();
                    list_audio_sessions(&mon.enumerator).map_err(|e| e.to_string())
                };

                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Live Audio Sessions");
                    match &sessions {
                        Ok(list) if list.is_empty() => {
                            ui.label(
                                egui::RichText::from("No active application audio sessions found.")
                                    .color(MUTED_COLOR),
                            );
                        }
                        Ok(list) => {
                            for sess in list {
                                let is_rule = rules
                                    .iter()
                                    .any(|r| r.eq_ignore_ascii_case(&sess.process_name));
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(&sess.process_name).strong());
                                    ui.label(format!(
                                        "(PID {}, Vol {}%, {})",
                                        sess.pid,
                                        (sess.volume * 100.0).round() as u32,
                                        if sess.is_muted { "Muted" } else { "Unmuted" }
                                    ));
                                    if is_rule {
                                        if ui.button("Remove Rule").clicked() {
                                            rules.retain(|r| {
                                                !r.eq_ignore_ascii_case(&sess.process_name)
                                            });
                                            Self::save_rules(app, &rules);
                                        }
                                    } else if ui.button("Add to Mute Rules").clicked() {
                                        rules.push(sess.process_name.clone());
                                        Self::save_rules(app, &rules);
                                    }
                                });
                            }
                        }
                        Err(e) => {
                            ui.colored_label(
                                WARNING_COLOR,
                                format!("Could not enumerate audio sessions: {}", e),
                            );
                        }
                    }
                });

                ui.separator();

                // Configured Rules + Manual Add
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Configured App Mute Rules");
                    ui.horizontal(|ui| {
                        ui.label("Add process (e.g., spotify.exe):");
                        ui.text_edit_singleline(&mut new_proc);
                        if ui.button("Add").clicked() {
                            let trimmed = new_proc.trim().to_string();
                            if !trimmed.is_empty()
                                && !rules.iter().any(|r| r.eq_ignore_ascii_case(&trimmed))
                            {
                                rules.push(trimmed);
                                Self::save_rules(app, &rules);
                                new_proc.clear();
                            }
                        }
                    });

                    ui.separator();
                    if rules.is_empty() {
                        ui.label(
                            egui::RichText::from("No app mute rules configured.")
                                .color(MUTED_COLOR),
                        );
                    } else {
                        let active_names: Vec<String> = sessions
                            .as_ref()
                            .map(|list| list.iter().map(|s| s.process_name.to_lowercase()).collect())
                            .unwrap_or_default();

                        let mut to_remove: Option<usize> = None;
                        for (idx, rule) in rules.iter().enumerate() {
                            let is_running = active_names.contains(&rule.to_lowercase());
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(rule).strong());
                                if is_running {
                                    ui.colored_label(SUCCESS_COLOR, "(Running)");
                                } else {
                                    ui.colored_label(MUTED_COLOR, "(Not running — rule saved)");
                                }
                                if ui.button("Remove").clicked() {
                                    to_remove = Some(idx);
                                }
                            });
                        }
                        if let Some(idx) = to_remove {
                            rules.remove(idx);
                            Self::save_rules(app, &rules);
                        }
                    }
                });
            });
        });

        ctx.data_mut(|d| d.insert_temp(input_id, new_proc));
    }

    fn save_rules(app: &mut AudioGuardianApp, rules: &[String]) {
        {
            let mut cfg = app.config.lock().unwrap();
            cfg.app_mute_processes = rules.to_vec();
            let _ = cfg.save();
        }
        app.monitor.lock().unwrap().app_mute_processes = rules.to_vec();
    }
}
