//! History view – shows event history of mute/unmute actions.

use crate::ui::AudioGuardianApp;
use eframe::egui;

pub struct HistoryView;

impl HistoryView {
    pub fn show(app: &mut AudioGuardianApp, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Event History");
            ui.separator();

            ui.label(
                "View recent mute/unmute events and state changes.",
            );
            ui.separator();

            // Read history from monitor (placeholder - no persistent history yet)
            let mon = app.monitor.lock().unwrap();
            let _ = mon.was_earphone_active_or_default;
            drop(mon);

            // Placeholder: show empty state
            if true {
                ui.label("No event history recorded yet.");
                ui.label(
                    egui::RichText::from("Event history will appear here as the app runs.")
                        .small()
                        .color(crate::ui::theme::MUTED_COLOR),
                );
            }

            ui.separator();

            // Controls
            if ui.button("Clear History").clicked() {
                // Placeholder for future implementation
            }
        });
    }
}
