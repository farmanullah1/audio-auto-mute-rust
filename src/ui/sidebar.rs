//! Sidebar navigation widget for Audio Guardian.
//!
//! Provides a persistent left sidebar with navigation to all 7 main views:
//! Dashboard, Devices, Automation, App Audio, History, Settings, Help & About.

use crate::ui::app::View;
use crate::ui::theme::{PRIMARY_COLOR, RADIUS_SM, SPACE_M, SPACE_S, SPACE_XL};

pub struct Sidebar;

impl Sidebar {
    pub fn show(ui: &mut eframe::egui::Ui, current_view: &mut View) -> bool {
        let mut quit_requested = false;
        ui.set_min_width(200.0);
        ui.vertical(|ui| {
            // App header at top of sidebar
            ui.add_space(SPACE_S);
            ui.with_layout(
                egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                |ui| {
                    ui.heading(egui::RichText::new("Audio Guardian").size(18.0).strong());
                    ui.label(
                        egui::RichText::new("v".to_owned() + env!("CARGO_PKG_VERSION"))
                            .small()
                            .color(crate::ui::theme::MUTED_COLOR),
                    );
                },
            );
            ui.add_space(SPACE_XL);
            ui.separator();
            ui.add_space(SPACE_S);

            // Navigation items
            nav_item(ui, "Dashboard", View::Dashboard, current_view, Some("📊"));
            nav_item(ui, "Devices", View::Devices, current_view, Some("🎧"));
            nav_item(ui, "Automation", View::Automation, current_view, Some("⚙️"));
            nav_item(ui, "App Audio", View::AppAudio, current_view, Some("🔊"));
            nav_item(ui, "History", View::History, current_view, Some("📈"));
            nav_item(ui, "Settings", View::Settings, current_view, Some("🛠️"));
            nav_item(
                ui,
                "Help & About",
                View::HelpAbout,
                current_view,
                Some("❓"),
            );

            ui.add_space(SPACE_XL);
            ui.separator();
            ui.add_space(SPACE_M);

            // Bottom actions
            if ui.button("Quit").clicked() {
                quit_requested = true;
            }
        });
        quit_requested
    }
}

/// Render a single navigation item
fn nav_item(
    ui: &mut eframe::egui::Ui,
    label: &str,
    view: View,
    current: &mut View,
    icon: Option<&str>,
) {
    let is_active = *current == view;

    let btn_response = ui
        .selectable_label(
            is_active,
            egui::RichText::new(format!("{} {}", icon.unwrap_or(""), label)).size(14.0),
        )
        .on_hover_text(label);

    if btn_response.clicked() {
        *current = view;
    }

    // Highlight active item background
    if is_active {
        let rect = btn_response.rect;
        ui.painter().rect_filled(
            rect.expand(2.0),
            RADIUS_SM,
            PRIMARY_COLOR.linear_multiply(0.15),
        );
    }
}
