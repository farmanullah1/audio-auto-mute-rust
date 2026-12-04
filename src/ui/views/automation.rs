//! Automation view – quiet hours and low-battery threshold configuration.

use crate::ui::AudioGuardianApp;
use eframe::egui;

pub struct AutomationView;

impl AutomationView {
    pub fn show(app: &mut AudioGuardianApp, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Automation Rules");
            ui.separator();

            // Quiet hours section
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.heading("Quiet Hours");
                ui.label("Disable auto-mute during scheduled quiet hours.");

                let config = app.config.lock().unwrap();
                let quiet_enabled = config.quiet_hours_enabled;
                let quiet_start = config.quiet_hours_start.clone();
                let quiet_hours_end = config.quiet_hours_end.clone();
                drop(config);

                let mut enabled = quiet_enabled;
                if ui.checkbox(&mut enabled, "Enable Quiet Hours").changed() {
                    app.config.lock().unwrap().quiet_hours_enabled = enabled;
                }

                ui.horizontal(|ui| {
                    ui.label("Start (HH:MM):");
                    let mut start = quiet_start.clone();
                    if ui.text_edit_singleline(&mut start).changed() {
                        app.config.lock().unwrap().quiet_hours_start = start.clone();
                    }
                    ui.label("End (HH:MM):");
                    let mut end = quiet_hours_end.clone();
                    if ui.text_edit_singleline(&mut end).changed() {
                        app.config.lock().unwrap().quiet_hours_end = end.clone();
                    }
                });
                ui.label(
                    egui::RichText::from("Enter times in 24-hour format (e.g., 22:00 to 07:00 for overnight)")
                        .small()
                        .color(crate::ui::theme::MUTED_COLOR),
                );
            });

            ui.separator();

            // Low battery threshold section
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.heading("Low Battery Threshold");

                let config = app.config.lock().unwrap();
                let threshold = config.low_battery_threshold;
                let warning_enabled = config.low_battery_warning_enabled;
                drop(config);

                let mut val = threshold;
                if ui.add(egui::DragValue::new(&mut val).range(0..=100)).changed() {
                    app.config.lock().unwrap().low_battery_threshold = val;
                }
                ui.label(
                    egui::RichText::from("Battery percentage at which low-battery warnings trigger.")
                        .small()
                        .color(crate::ui::theme::MUTED_COLOR),
                );

                ui.separator();

                let mut warn = warning_enabled;
                if ui.checkbox(&mut warn, "Enable Low Battery Warnings").changed() {
                    app.config.lock().unwrap().low_battery_warning_enabled = warn;
                }
                ui.label(
                    egui::RichText::from("Show warnings when earphone battery drops below threshold.")
                        .small()
                        .color(crate::ui::theme::MUTED_COLOR),
                );
            });

            ui.separator();

            // Charging awareness section
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.heading("Charging Awareness");
                ui.label("Restore audio when charging starts while in standby mode.");

                ui.label(
                    egui::RichText::from("When charging begins while protection is in standby, audio is automatically restored.")
                        .small()
                        .color(crate::ui::theme::MUTED_COLOR),
                );
                ui.label(
                    egui::RichText::from("This feature is always active when battery monitoring is enabled.")
                        .small()
                        .color(crate::ui::theme::MUTED_COLOR),
                );
            });
        });
    }
}
