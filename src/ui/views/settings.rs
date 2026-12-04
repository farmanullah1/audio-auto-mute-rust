//! Settings view – grouped configuration sections.

use crate::ui::AudioGuardianApp;
use crate::ui::theme::hint_text;
use eframe::egui;
use tracing::error;

pub struct SettingsView;

impl SettingsView {
    pub fn show(app: &mut AudioGuardianApp, ctx: &egui::Context) {
        let panel_content = |ui: &mut egui::Ui| {
            ui.heading("Settings");
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| {
                settings_section(ui, app, "General", settings_general);
                ui.separator();
                settings_section(ui, app, "Protection & Audio", settings_protection_audio);
                ui.separator();
                settings_section(ui, app, "Battery & Alerts", settings_battery_alerts);
                ui.separator();
                settings_section(ui, app, "System", settings_system);
                ui.separator();
                settings_section(ui, app, "Auto-Updater", settings_updater);
                ui.separator();
                settings_section(ui, app, "Backup & Restore", settings_backup_restore);
            });

            ui.separator();

            if ui.button("Save Configuration").clicked() {
                if let Err(e) = app.config.lock().unwrap().save() {
                    error!("Failed to save config: {}", e);
                } else {
                    ui.colored_label(egui::Color32::from_rgb(76, 175, 80), "Configuration saved!");
                }
            }
        };

        egui::CentralPanel::default().show(ctx, panel_content);
    }
}

fn settings_section<F: FnOnce(&mut egui::Ui, &mut AudioGuardianApp)>(
    ui: &mut egui::Ui,
    app: &mut AudioGuardianApp,
    title: &str,
    content: F,
) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.heading(title);
        ui.add_space(crate::ui::theme::SPACE_S);
        content(ui, app);
    });
}

fn settings_general(ui: &mut egui::Ui, app: &mut AudioGuardianApp) {
    let config = app.config.lock().unwrap();
    let theme = config.theme.clone();
    drop(config);

    ui.label("Theme:");
    let mut theme_local = theme.clone();
    egui::ComboBox::new("theme_selector", "")
        .selected_text(&theme_local)
        .show_ui(ui, |ui| {
            for t in &["system", "light", "dark"] {
                ui.selectable_value(&mut theme_local, t.to_string(), *t);
            }
        });
    if theme_local != theme {
        app.set_theme(ui.ctx(), &theme_local);
    }
    hint_text(ui, "UI theme: system follows OS preference");
}

fn settings_protection_audio(ui: &mut egui::Ui, app: &mut AudioGuardianApp) {
    let config = app.config.lock().unwrap();
    let mute_new_default_only = config.mute_new_default_only;
    let mute_all_non_earphone_outputs = config.mute_all_non_earphone_outputs;
    let restore_on_earphone_reconnect = config.restore_on_earphone_reconnect;
    let pause_media_on_disconnect = config.pause_media_on_disconnect;
    let notify_on_disconnect = config.notify_on_disconnect;
    let safe_volume_cap = config.safe_volume_cap.unwrap_or(0);
    drop(config);

    let mut mute_new = mute_new_default_only;
    if ui
        .checkbox(&mut mute_new, "Mute New Default Only")
        .changed()
    {
        app.config.lock().unwrap().mute_new_default_only = mute_new;
    }
    hint_text(
        ui,
        "Mute only the new default output device when earphones disconnect.",
    );

    let mut mute_all = mute_all_non_earphone_outputs;
    if ui
        .checkbox(&mut mute_all, "Mute All Non-Earphone Outputs")
        .changed()
    {
        app.config.lock().unwrap().mute_all_non_earphone_outputs = mute_all;
    }
    hint_text(
        ui,
        "Mute all active playback endpoints (except earphones) on disconnect.",
    );

    let mut restore = restore_on_earphone_reconnect;
    if ui
        .checkbox(&mut restore, "Restore on Earphone Reconnect")
        .changed()
    {
        app.config.lock().unwrap().restore_on_earphone_reconnect = restore;
    }
    hint_text(ui, "Restore previous mute state when earphones reconnect.");

    let mut pause = pause_media_on_disconnect;
    if ui
        .checkbox(&mut pause, "Pause Media on Disconnect")
        .changed()
    {
        app.config.lock().unwrap().pause_media_on_disconnect = pause;
    }
    hint_text(ui, "Send Play/Pause media key when earphones disconnect.");

    let mut notify = notify_on_disconnect;
    if ui.checkbox(&mut notify, "Desktop Notifications").changed() {
        app.config.lock().unwrap().notify_on_disconnect = notify;
    }
    hint_text(ui, "Show Windows toast notifications on disconnect.");

    let mut safe_vol = safe_volume_cap;
    if ui
        .add(egui::DragValue::new(&mut safe_vol).range(0..=100))
        .changed()
    {
        let mut cfg = app.config.lock().unwrap();
        cfg.safe_volume_cap = if safe_vol == 0 { None } else { Some(safe_vol) };
    }
    hint_text(
        ui,
        "Cap speaker volume when muting to prevent loud bursts if accidentally unmuted.",
    );
}

fn settings_battery_alerts(ui: &mut egui::Ui, app: &mut AudioGuardianApp) {
    let config = app.config.lock().unwrap();
    let batt_enabled = config.battery_monitoring_enabled;
    let batt_interval = config.battery_check_interval_secs;
    let warn_enabled = config.low_battery_warning_enabled;
    let threshold = config.low_battery_threshold;
    drop(config);

    let mut batt = batt_enabled;
    if ui.checkbox(&mut batt, "Battery Monitoring").changed() {
        app.config.lock().unwrap().battery_monitoring_enabled = batt;
    }
    hint_text(ui, "Continuously monitor earphone battery levels.");

    let mut interval = batt_interval;
    if ui
        .add(egui::DragValue::new(&mut interval).range(1.0..=3600.0))
        .changed()
    {
        app.config.lock().unwrap().battery_check_interval_secs = interval;
    }
    hint_text(ui, "How often to check earphone battery levels.");

    let mut warn = warn_enabled;
    if ui.checkbox(&mut warn, "Low Battery Warning").changed() {
        app.config.lock().unwrap().low_battery_warning_enabled = warn;
    }
    hint_text(
        ui,
        "Show warnings when earphone battery drops below threshold.",
    );

    let mut threshold = threshold;
    if ui
        .add(egui::DragValue::new(&mut threshold).range(0..=100))
        .changed()
    {
        app.config.lock().unwrap().low_battery_threshold = threshold;
    }
    hint_text(ui, "Battery percentage at which to warn about low battery.");
}

fn settings_system(ui: &mut egui::Ui, app: &mut AudioGuardianApp) {
    let config = app.config.lock().unwrap();
    let start_on_boot = config.start_on_boot;
    let minimize_to_tray = config.minimize_to_tray;
    let close_to_tray = config.close_to_tray;
    let quiet_hours_enabled = config.quiet_hours_enabled;
    let quiet_hours_start = config.quiet_hours_start.clone();
    let quiet_hours_end = config.quiet_hours_end.clone();
    drop(config);

    let mut min_tray = minimize_to_tray;
    if ui
        .checkbox(&mut min_tray, "Minimize to System Tray")
        .changed()
    {
        let mut cfg = app.config.lock().unwrap();
        cfg.minimize_to_tray = min_tray;
        let _ = cfg.save();
    }
    hint_text(ui, "Hide the window to the system tray when minimized.");

    let mut close_tray = close_to_tray;
    if ui
        .checkbox(&mut close_tray, "Close Window to System Tray")
        .changed()
    {
        let mut cfg = app.config.lock().unwrap();
        cfg.close_to_tray = close_tray;
        let _ = cfg.save();
    }
    hint_text(
        ui,
        "Keep Audio Guardian running in the tray when clicking the window close button. Use Tray -> Quit or Sidebar -> Quit to exit completely.",
    );

    ui.separator();

    let mut boot = start_on_boot;
    if ui.checkbox(&mut boot, "Start on Windows Boot").changed() {
        let result = if boot {
            crate::config::Config::enable_start_on_boot()
        } else {
            crate::config::Config::disable_start_on_boot()
        };
        if let Err(e) = result {
            error!("Failed to update startup setting: {}", e);
        } else {
            app.config.lock().unwrap().start_on_boot = boot;
        }
    }
    hint_text(
        ui,
        "Launch Audio Guardian automatically when Windows starts.",
    );

    ui.separator();

    let mut quiet = quiet_hours_enabled;
    if ui.checkbox(&mut quiet, "Quiet Hours").changed() {
        app.config.lock().unwrap().quiet_hours_enabled = quiet;
    }
    hint_text(ui, "Disable auto-mute during scheduled quiet hours.");

    let mut start = quiet_hours_start.clone();
    if ui.text_edit_singleline(&mut start).changed() {
        app.config.lock().unwrap().quiet_hours_start = start.clone();
    }
    hint_text(
        ui,
        "Start time for quiet hours (24-hour format, e.g., 22:00).",
    );

    let mut end = quiet_hours_end.clone();
    if ui.text_edit_singleline(&mut end).changed() {
        app.config.lock().unwrap().quiet_hours_end = end.clone();
    }
    hint_text(
        ui,
        "End time for quiet hours (24-hour format, e.g., 07:00).",
    );
}

fn settings_updater(ui: &mut egui::Ui, _app: &mut AudioGuardianApp) {
    let state_id = egui::Id::new("settings_updater_state");
    let mut latest_info = ui
        .ctx()
        .data_mut(|d| d.get_temp::<Option<crate::updater::UpdateInfo>>(state_id))
        .unwrap_or(None);

    ui.label(format!("Current version: {}", env!("CARGO_PKG_VERSION")));
    ui.horizontal(|ui| {
        if ui.button("Check for Updates").clicked() {
            let version = env!("CARGO_PKG_VERSION").to_string();
            latest_info = crate::updater::check_and_notify(&version);
        }
        if let Some(ref info) = latest_info
            && ui
                .button(format!("Download & Verify v{}", info.latest_version))
                .clicked()
        {
            crate::updater::download_and_apply_update(
                &info.download_url,
                info.checksum_url.as_deref(),
            );
        }
    });
    hint_text(
        ui,
        "Checks GitHub Releases over HTTPS and verifies SHA-256 checksums before applying (unsigned checksum manifest).",
    );
    ui.ctx().data_mut(|d| d.insert_temp(state_id, latest_info));
}

#[derive(Default, Clone)]
struct BackupUiState {
    export_json: String,
    import_json: String,
    preview_changes: Vec<String>,
    status: Option<(bool, String)>,
}

fn settings_backup_restore(ui: &mut egui::Ui, app: &mut AudioGuardianApp) {
    let state_id = egui::Id::new("settings_backup_state");
    let mut st = ui
        .ctx()
        .data_mut(|d| d.get_temp::<BackupUiState>(state_id))
        .unwrap_or_default();

    ui.horizontal_wrapped(|ui| {
        if ui.button("Export Config JSON").clicked() {
            match app.config.lock().unwrap().export_backup_json() {
                Ok(json) => {
                    st.export_json = json;
                    st.status = Some((true, "Exported current configuration JSON.".to_string()));
                }
                Err(e) => st.status = Some((false, e)),
            }
        }
        if ui.button("Open Config Folder").clicked() {
            let dir = crate::config::Config::config_dir();
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::process::Command::new("explorer").arg(dir).spawn();
        }
    });

    if !st.export_json.is_empty() {
        ui.label("Exported Configuration:");
        ui.text_edit_multiline(&mut st.export_json);
    }

    ui.collapsing("Import & Restore Configuration", |ui| {
        ui.text_edit_multiline(&mut st.import_json);
        ui.horizontal(|ui| {
            if ui.button("Preview Import").clicked() {
                match app
                    .config
                    .lock()
                    .unwrap()
                    .preview_config_import(&st.import_json)
                {
                    Ok((_, changes)) => {
                        st.preview_changes = changes;
                        st.status = Some((
                            true,
                            "Valid configuration JSON. Review changes below.".to_string(),
                        ));
                    }
                    Err(e) => {
                        st.preview_changes.clear();
                        st.status = Some((false, e));
                    }
                }
            }
            if ui.button("Create Recovery Backup & Apply").clicked() {
                let preview = app
                    .config
                    .lock()
                    .unwrap()
                    .preview_config_import(&st.import_json);
                match preview {
                    Ok((new_cfg, _)) => {
                        let mut cfg = app.config.lock().unwrap();
                        let backup_res = cfg.create_recovery_backup();
                        *cfg = new_cfg;
                        if let Err(e) = cfg.save() {
                            st.status =
                                Some((false, format!("Failed to save imported config: {}", e)));
                        } else {
                            drop(cfg);
                            app.monitor.lock().unwrap().rescan_devices();
                            st.preview_changes.clear();
                            let backup_note = match backup_res {
                                Ok(p) => format!("Recovery copy saved to {}", p.display()),
                                Err(_) => "Config applied.".to_string(),
                            };
                            st.status =
                                Some((true, format!("Configuration restored. {}", backup_note)));
                        }
                    }
                    Err(e) => st.status = Some((false, e)),
                }
            }
        });

        for change in &st.preview_changes {
            ui.label(format!("• {}", change));
        }
    });

    if let Some((ok, ref msg)) = st.status {
        let color = if ok {
            crate::ui::theme::SUCCESS_COLOR
        } else {
            crate::ui::theme::DANGER_COLOR
        };
        ui.colored_label(color, msg);
    }

    ui.ctx().data_mut(|d| d.insert_temp(state_id, st));
}
