//! Devices view – lists available audio playback endpoints and allows
//! selecting the tracked earphone device.

use crate::audio::devices::{discover_tracked_earphone, get_device_enumerator};
use crate::ui::AudioGuardianApp;
use eframe::egui;

pub struct DevicesView;

impl DevicesView {
    pub fn show(app: &mut AudioGuardianApp, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Audio Devices");
            ui.separator();

            let _enumerator = match get_device_enumerator() {
                Ok(e) => e,
                Err(e) => {
                    ui.colored_label(
                        egui::Color32::from_rgb(244, 67, 54),
                        format!("Failed to enumerate audio devices: {}", e),
                    );
                    return;
                }
            };

            // Device list summary
            ui.heading("Playback Endpoints");
            ui.label(
                "Use --list-devices on the command line to see all available endpoints.",
            );
            ui.separator();

            // Tracked earphone section
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.heading("Tracked Earphone");
                let mon = app.monitor.lock().unwrap();
                let tracked_id = mon.tracked_earphone_id.clone();
                let tracked_name = mon.tracked_earphone_name.clone();
                drop(mon);

                ui.label(format!("Device ID: {}", tracked_id.unwrap_or_default()));
                ui.label(format!("Device Name: {}", tracked_name.unwrap_or_default()));

                ui.separator();

                if ui.button("Re-detect Earphone").clicked() {
                    let mon = app.monitor.lock().unwrap();
                    let (id, name) = discover_tracked_earphone(
                        &mon.enumerator,
                        mon.target_earphone_name.as_deref(),
                        mon.target_earphone_id.as_deref(),
                    );
                    drop(mon);
                    let mut m = app.monitor.lock().unwrap();
                    m.tracked_earphone_id = id;
                    m.tracked_earphone_name = name;
                }
                ui.label(
                    egui::RichText::from("Detects your wireless earphones by name or ID.")
                        .small()
                        .color(crate::ui::theme::MUTED_COLOR),
                );
            });

            ui.separator();

            // Manual device ID entry
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.heading("Manual Device ID Entry");
                ui.label(
                    "Enter the device ID manually if auto-detection fails.",
                );
                let config = app.config.lock().unwrap();
                let current_id = config.earphone_device_id.clone().unwrap_or_default();
                drop(config);

                let mut new_id = current_id;
                if ui.text_edit_singleline(&mut new_id).changed() {
                    let mut cfg = app.config.lock().unwrap();
                    cfg.earphone_device_id = if new_id.is_empty() {
                        None
                    } else {
                        Some(new_id.clone())
                    };
                }
                ui.label(
                    egui::RichText::from("Endpoint ID from --list-devices (optional, exact match)")
                        .small()
                        .color(crate::ui::theme::MUTED_COLOR),
                );
            });
        });
    }
}
