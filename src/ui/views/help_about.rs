//! Help & About view – version info, license, and links.

use crate::ui::AudioGuardianApp;
use eframe::egui;

pub struct HelpAboutView;

impl HelpAboutView {
    pub fn show(_app: &mut AudioGuardianApp, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Help & About");
            ui.separator();

            ui.heading("Audio Guardian Rust");
            ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
            ui.separator();

            ui.heading("About");
            ui.label(
                "Windows application that automatically mutes your laptop speakers \
                when your wireless earphones disconnect (low battery), and restores \
                audio when they reconnect or start charging.",
            );
            ui.separator();

            ui.heading("Features");
            ui.label("• Auto-mute on earphone disconnect");
            ui.label("• Auto-unmute on earphone reconnect");
            ui.label("• Battery monitoring with low-battery warnings");
            ui.label("• Quiet hours scheduling");
            ui.label("• Global hotkey (Ctrl+Alt+M)");
            ui.label("• Per-device profiles");
            ui.label("• Charging awareness");
            ui.label("• App-specific mute");
            ui.label("• Battery history graph");
            ui.label("• Auto-updater");
            ui.separator();

            ui.heading("Project");
            ui.label("Repository: https://github.com/farmanullah1/audio-auto-mute-rust");
            ui.label("License: MIT");
            ui.separator();

            ui.heading("How to Use");
            ui.label(
                "1. Launch the app: audio-auto-mute-rust.exe --gui\n\
                 2. The app will auto-detect your wireless earphones.\n\
                 3. Configure settings in the Settings view.\n\
                 4. The app runs in the background and mutes audio when earphones disconnect.",
            );
            ui.separator();

            ui.heading("Troubleshooting");
            ui.label(
                "• Use --list-devices to see available audio endpoints.\n\
                 • Use --test-mute to test mute/unmute functionality.\n\
                 • Use --battery to query Bluetooth battery status.\n\
                 • Check the log file if configured for detailed diagnostics.",
            );
        });
    }
}
