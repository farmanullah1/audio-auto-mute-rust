//! Design system tokens for Audio Guardian UI.
//!
//! Provides a consistent color palette, spacing scale, corner radii,
//! and helper functions used across all UI pages.

use eframe::egui;

/// Primary brand color (blue used for active/armed states)
pub const PRIMARY_COLOR: egui::Color32 = egui::Color32::from_rgb(0, 122, 204);
/// Success color (green for connected/armed/healthy)
pub const SUCCESS_COLOR: egui::Color32 = egui::Color32::from_rgb(76, 175, 80);
/// Warning color (amber for caution states)
pub const WARNING_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 152, 0);
/// Danger color (red for disconnected/standby/errors)
pub const DANGER_COLOR: egui::Color32 = egui::Color32::from_rgb(244, 67, 54);
/// Muted text color for secondary labels
pub const MUTED_COLOR: egui::Color32 = egui::Color32::from_rgb(158, 158, 158);
/// Background color for card panels
pub const CARD_BG: egui::Color32 = egui::Color32::from_rgb(45, 45, 45);
/// Background color for the sidebar
pub const SIDEBAR_BG: egui::Color32 = egui::Color32::from_rgb(32, 32, 32);
/// Background color for the active sidebar item
pub const SIDEBAR_ACTIVE: egui::Color32 = egui::Color32::from_rgb(60, 60, 60);
/// Border color for panels
pub const BORDER_COLOR: egui::Color32 = egui::Color32::from_rgb(64, 64, 64);

/// Spacing scale (px)
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_S: f32 = 8.0;
pub const SPACE_M: f32 = 12.0;
pub const SPACE_L: f32 = 16.0;
pub const SPACE_XL: f32 = 24.0;
pub const SPACE_XXL: f32 = 32.0;

/// Corner radius for panels and buttons
pub const RADIUS_SM: f32 = 4.0;
pub const RADIUS_MD: f32 = 6.0;
pub const RADIUS_LG: f32 = 8.0;

/// Apply theme from config string
pub fn apply_theme(ctx: &egui::Context, theme: &str) {
    match theme {
        "light" => ctx.set_visuals(egui::Visuals::light()),
        "dark" => ctx.set_visuals(egui::Visuals::dark()),
        _ => {
            ctx.set_visuals(egui::Visuals::default());
        }
    }
}

/// Create a styled card frame with consistent padding and corner radius
pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(CARD_BG)
        .corner_radius(RADIUS_MD)
        .inner_margin(SPACE_L)
        .outer_margin(SPACE_S)
}

/// Create a styled section heading
pub fn section_heading(ui: &mut egui::Ui, text: &str) {
    ui.heading(text);
    ui.separator();
}

/// Create a hint text label (muted, small)
pub fn hint_text(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::from(text)
            .small()
            .color(MUTED_COLOR),
    );
}
