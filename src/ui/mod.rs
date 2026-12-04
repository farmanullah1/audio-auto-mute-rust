mod app;
mod sidebar;
mod theme;
mod tray;
mod views;

pub use app::{AudioGuardianApp, View};
pub use sidebar::Sidebar;
pub use theme::{
    apply_theme, card_frame, hint_text, section_heading,
    CARD_BG, DANGER_COLOR, MUTED_COLOR, PRIMARY_COLOR, RADIUS_MD, RADIUS_SM,
    SIDEBAR_ACTIVE, SIDEBAR_BG, SPACE_L, SPACE_M, SPACE_S, SPACE_XL,
    SUCCESS_COLOR, WARNING_COLOR,
};
pub use tray::TrayManager;
pub use views::{
    AppAudioView, AutomationView, DashboardView, DevicesView, HelpAboutView,
    HistoryView, SettingsView, SetupWizard,
};
