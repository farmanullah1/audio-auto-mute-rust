mod app;
mod sidebar;
mod theme;
pub mod tray;
mod views;

pub use app::{AudioGuardianApp, View};
pub use sidebar::Sidebar;
pub use theme::{
    BORDER_COLOR, CARD_BG, DANGER_COLOR, MUTED_COLOR, PRIMARY_COLOR, RADIUS_LG, RADIUS_MD,
    RADIUS_SM, SIDEBAR_ACTIVE, SIDEBAR_BG, SPACE_L, SPACE_M, SPACE_S, SPACE_XL, SPACE_XS,
    SPACE_XXL, SUCCESS_COLOR, WARNING_COLOR, apply_theme, card_frame, hint_text, section_heading,
};
pub use tray::{TrayCommand, TrayManager};
pub use views::{
    AppAudioView, AutomationView, DashboardView, DevicesView, HelpAboutView, HistoryView,
    SettingsView, SetupWizard,
};
