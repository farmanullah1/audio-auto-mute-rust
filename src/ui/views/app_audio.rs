//! App Audio view – app-specific mute configuration.

use crate::ui::AudioGuardianApp;
use eframe::egui;

pub struct AppAudioView;

impl AppAudioView {
    pub fn show(app: &mut AudioGuardianApp, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("App-Specific Mute");
            ui.separator();

            ui.label(
                "Mute specific processes (by name) when earphones disconnect, \
                and restore them when earphones reconnect.",
            );
            ui.separator();

            // Enable toggle
            let config = app.config.lock().unwrap();
            let mut enabled = config.app_specific_mute_enabled;
            let processes = config.app_mute_processes.clone();
            drop(config);

            if ui.checkbox(&mut enabled, "Enable App-Specific Mute").changed() {
                app.config.lock().unwrap().app_specific_mute_enabled = enabled;
            }

            ui.separator();

            // Process list
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.heading("Process Names");
                ui.label(
                    "Enter process names separated by commas (e.g., chrome.exe, spotify.exe, discord.exe)",
                );

                let mut processes = processes.join(", ");
                if ui.text_edit_singleline(&mut processes).changed() {
                    let new_list: Vec<String> = processes
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    app.config.lock().unwrap().app_mute_processes = new_list;
                }

                if processes.is_empty() {
                    ui.label(
                        egui::RichText::from("No processes configured.")
                            .small()
                            .color(crate::ui::theme::MUTED_COLOR),
                    );
                } else {
                    ui.separator();
                    ui.label("Configured processes:");
                    let config = app.config.lock().unwrap();
                    for p in &config.app_mute_processes {
                        ui.label(format!("• {}", p));
                    }
                    drop(config);
                }
            });
        });
    }
}
