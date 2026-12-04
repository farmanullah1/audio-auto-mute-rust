//! Devices & Profiles view – graphical playback endpoint picker,
//! per-device aliases, profile CRUD, and profile JSON import/export.

use crate::audio::devices::{RenderDeviceInfo, list_render_devices};
use crate::config::DeviceProfile;
use crate::ui::AudioGuardianApp;
use eframe::egui;

pub struct DevicesView;

#[derive(Default)]
struct DevicesUiState {
    selected_profile_id: Option<String>,
    editing_profile: Option<DeviceProfile>,
    import_json: String,
    export_json: String,
    status_msg: Option<(bool, String)>,
}

impl DevicesView {
    pub fn show(app: &mut AudioGuardianApp, ctx: &egui::Context) {
        let state_id = egui::Id::new("devices_view_state");
        let ui_state = ctx
            .data_mut(|d| d.get_temp::<std::sync::Arc<std::sync::Mutex<DevicesUiState>>>(state_id))
            .unwrap_or_else(|| {
                let arc = std::sync::Arc::new(std::sync::Mutex::new(DevicesUiState::default()));
                ctx.data_mut(|d| d.insert_temp(state_id, arc.clone()));
                arc
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Devices & Profiles");
                ui.separator();

                let _endpoints: Vec<RenderDeviceInfo> = {
                    let mon = app.monitor.lock().unwrap();
                    list_render_devices(&mon.enumerator)
                };

                let tracked_id = {
                    let mon = app.monitor.lock().unwrap();
                    mon.tracked_earphone_id.clone()
                };
                let tracked_name = {
                    let mon = app.monitor.lock().unwrap();
                    mon.tracked_earphone_name.clone()
                };

                // Active tracked device summary + Bluetooth settings shortcut
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Active Protection Target");
                    ui.label(format!(
                        "Device: {}",
                        tracked_name.as_deref().unwrap_or("None selected")
                    ));
                    ui.horizontal(|ui| {
                        if ui.button("Rescan Devices").clicked() {
                            app.monitor.lock().unwrap().rescan_devices();
                        }
                        if ui.button("Open Windows Bluetooth Settings").clicked() {
                            let _ = std::process::Command::new("cmd")
                                .args(["/C", "start", "ms-settings:bluetooth"])
                                .spawn();
                        }
                    });
                    if let Some(ref id) = tracked_id {
                        ui.collapsing("Technical Details", |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(id).monospace().small());
                                if ui.button("Copy ID").clicked() {
                                    ctx.copy_text(id.clone());
                                }
                            });
                        });
                    }
                });

                ui.separator();

                // Tracked device configuration panel
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Configure Tracked Earphone");

                    let mut tracked_id_edit = tracked_id.clone().unwrap_or_default();
                    if ui.text_edit_singleline(&mut tracked_id_edit).changed() {
                        let mut cfg = app.config.lock().unwrap();
                        cfg.earphone_device_id = if tracked_id_edit.is_empty() {
                            None
                        } else {
                            Some(tracked_id_edit.clone())
                        };
                    }

                    let mut tracked_name_edit = tracked_name.clone().unwrap_or_default();
                    if ui.text_edit_singleline(&mut tracked_name_edit).changed() {
                        let mut cfg = app.config.lock().unwrap();
                        cfg.earphone_device_name = if tracked_name_edit.is_empty() {
                            None
                        } else {
                            Some(tracked_name_edit.clone())
                        };
                    }

                    ui.separator();

                    // Profile CRUD
                    ui.heading("Device Profiles");
                    ui.label("Create per-device settings (battery threshold, volume cap, etc.)");

                    let state = ui_state.lock().unwrap();
                    let _editing_profile = state.editing_profile.clone();
                    let selected_profile_id = state.selected_profile_id.clone();
                    drop(state);

                    if let Some(profile_id) = &selected_profile_id {
                        let config = app.config.lock().unwrap();
                        if let Some(profile) = config.profiles.get(profile_id) {
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.heading(format!("Profile: {}", profile.name));
                                ui.label(format!(
                                    "Low Battery Threshold: {}%",
                                    profile.low_battery_threshold
                                ));
                                ui.label(format!(
                                    "Safe Volume Cap: {}",
                                    profile
                                        .safe_volume_cap
                                        .map(|c| c.to_string())
                                        .unwrap_or_else(|| "None".to_string())
                                ));
                                ui.label(format!(
                                    "Mute New Default: {}",
                                    profile.mute_new_default_only
                                ));
                                ui.label(format!(
                                    "Pause Media: {}",
                                    profile.pause_media_on_disconnect
                                ));
                                ui.label(format!(
                                    "Notify on Disconnect: {}",
                                    profile.notify_on_disconnect
                                ));
                            });
                        } else {
                            ui.label("Profile not found.");
                        }
                    } else {
                        ui.label("No profile selected.");
                    }

                    ui.separator();

                    ui.label("Available Profiles:");
                    let config = app.config.lock().unwrap();
                    let profiles: Vec<(String, DeviceProfile)> = config
                        .profiles
                        .iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect();
                    drop(config);

                    for (profile_id, profile) in profiles {
                        ui.horizontal(|ui| {
                            if ui
                                .selectable_label(
                                    selected_profile_id.as_ref() == Some(&profile_id),
                                    profile.name.as_str(),
                                )
                                .clicked()
                            {
                                let mut app_config = app.config.lock().unwrap();
                                app_config.profiles.remove(&profile_id);
                                app_config
                                    .profiles
                                    .insert(profile_id.clone(), profile.clone());
                                drop(app_config);
                                app.current_view = crate::ui::app::View::Settings;
                            }
                        });
                    }
                });
            });

            ui.separator();

            // Import/Export
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.heading("Import/Export Profiles");

                let state = ui_state.lock().unwrap();
                let mut import_json = state.import_json.clone();
                let mut export_json = state.export_json.clone();
                drop(state);

                ui.horizontal(|ui| {
                    ui.label("Import JSON:");
                    if ui.text_edit_singleline(&mut import_json).changed() {
                        let mut state = ui_state.lock().unwrap();
                        state.import_json = import_json.clone();
                        drop(state);
                        let mut state = ui_state.lock().unwrap();
                        state.import_json = import_json.clone();
                        drop(state);
                    }
                });

                if ui.button("Import Profiles").clicked() {
                    let state = ui_state.lock().unwrap();
                    let import_json = state.import_json.clone();
                    drop(state);
                    if let Ok(imported) = serde_json::from_str::<
                        std::collections::HashMap<String, DeviceProfile>,
                    >(&import_json)
                    {
                        let mut config = app.config.lock().unwrap();
                        for (id, profile) in imported {
                            config.profiles.insert(id, profile);
                        }
                        drop(config);
                        let mut state = ui_state.lock().unwrap();
                        state.status_msg =
                            Some((true, "Profiles imported successfully.".to_string()));
                        drop(state);
                    } else {
                        let mut state = ui_state.lock().unwrap();
                        state.status_msg = Some((false, "Invalid JSON format.".to_string()));
                        drop(state);
                    }
                }

                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("Export JSON:");
                    let state = ui_state.lock().unwrap();
                    let config = app.config.lock().unwrap();
                    let profiles_json = serde_json::to_string_pretty(&config.profiles).unwrap();
                    drop(config);
                    drop(state);
                    ui.text_edit_singleline(&mut export_json);
                    if ui.button("Export Profiles").clicked() {
                        let mut state = ui_state.lock().unwrap();
                        state.export_json = profiles_json.clone();
                        drop(state);
                    }
                });
            });
        });
    }
}
