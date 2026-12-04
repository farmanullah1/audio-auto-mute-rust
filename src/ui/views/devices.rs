//! Devices & Profiles view – graphical playback endpoint picker,
//! per-device aliases, profile CRUD, and profile JSON import/export.

use crate::audio::devices::{RenderDeviceInfo, list_render_devices};
use crate::config::{ConfiguredDevice, DeviceProfile};
use crate::ui::AudioGuardianApp;
use crate::ui::theme::{DANGER_COLOR, MUTED_COLOR, PRIMARY_COLOR, SUCCESS_COLOR};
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

                let endpoints: Vec<RenderDeviceInfo> = {
                    let mon = app.monitor.lock().unwrap();
                    list_render_devices(&mon.enumerator)
                };

                let (tracked_id, tracked_name) = {
                    let mon = app.monitor.lock().unwrap();
                    (
                        mon.tracked_earphone_id.clone(),
                        mon.tracked_earphone_name.clone(),
                    )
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

                // Graphical Playback Endpoint Picker
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Detected Playback Endpoints");
                    if endpoints.is_empty() {
                        ui.label("No audio playback endpoints detected.");
                    } else {
                        for ep in &endpoints {
                            let is_selected = tracked_id.as_deref() == Some(&ep.id);
                            ui.horizontal(|ui| {
                                let status_color = if ep.is_active {
                                    SUCCESS_COLOR
                                } else {
                                    MUTED_COLOR
                                };
                                let status_text = if ep.is_active { "Active" } else { "Unplugged" };
                                let kind_text = if ep.is_earphone_candidate {
                                    "Earphones"
                                } else {
                                    "Output"
                                };

                                ui.colored_label(
                                    status_color,
                                    format!("[{} | {}]", kind_text, status_text),
                                );
                                ui.label(egui::RichText::new(&ep.name).strong());
                                if ep.is_default {
                                    ui.colored_label(PRIMARY_COLOR, "(Default)");
                                }
                                if is_selected {
                                    ui.colored_label(SUCCESS_COLOR, "✓ Protected");
                                } else if ui.button("Select to Protect").clicked() {
                                    {
                                        let mut cfg = app.config.lock().unwrap();
                                        cfg.earphone_device_id = Some(ep.id.clone());
                                        cfg.earphone_device_name = Some(ep.name.clone());
                                        if !cfg.configured_devices.iter().any(|d| d.id == ep.id) {
                                            let next_prio = cfg.configured_devices.len() as u32;
                                            cfg.configured_devices.push(ConfiguredDevice {
                                                id: ep.id.clone(),
                                                name: ep.name.clone(),
                                                alias: None,
                                                priority: next_prio,
                                                enabled: true,
                                            });
                                        }
                                        let _ = cfg.save();
                                    }
                                    app.monitor.lock().unwrap().rescan_devices();
                                }
                            });
                        }
                    }
                });

                ui.separator();

                // Configured Devices list
                let configured_devices = {
                    let cfg = app.config.lock().unwrap();
                    cfg.configured_devices.clone()
                };

                let mut st = ui_state.lock().unwrap();

                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading("Configured Devices & Profiles");
                    if configured_devices.is_empty() {
                        ui.label(
                            egui::RichText::from(
                                "No configured devices yet. Select an endpoint above.",
                            )
                            .color(MUTED_COLOR),
                        );
                    } else {
                        for dev in &configured_devices {
                            let display_name = dev
                                .alias
                                .as_deref()
                                .filter(|a| !a.is_empty())
                                .unwrap_or(&dev.name);
                            ui.horizontal(|ui| {
                                ui.label(format!(
                                    "#{} {} ({})",
                                    dev.priority + 1,
                                    display_name,
                                    if dev.enabled { "Enabled" } else { "Disabled" }
                                ));
                                if ui.button("Edit Profile").clicked() {
                                    let prof = {
                                        let cfg = app.config.lock().unwrap();
                                        cfg.get_profile_for_device(&dev.id)
                                    };
                                    st.selected_profile_id = Some(dev.id.clone());
                                    st.editing_profile = Some(prof);
                                    st.status_msg = None;
                                }
                                if ui.button("Remove").clicked() {
                                    {
                                        let mut cfg = app.config.lock().unwrap();
                                        cfg.configured_devices.retain(|d| d.id != dev.id);
                                        cfg.delete_profile(&dev.id);
                                        let _ = cfg.save();
                                    }
                                    if st.selected_profile_id.as_deref() == Some(&dev.id) {
                                        st.selected_profile_id = None;
                                        st.editing_profile = None;
                                    }
                                }
                            });
                        }
                    }
                });

                // Profile Editor
                if let Some(mut prof) = st.editing_profile.clone() {
                    let dev_id = st.selected_profile_id.clone().unwrap_or_default();
                    ui.separator();
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.heading("Profile Editor");
                        ui.horizontal(|ui| {
                            ui.label("Profile Name:");
                            ui.text_edit_singleline(&mut prof.name);
                        });
                        ui.horizontal(|ui| {
                            ui.label("Local Alias (optional):");
                            let mut alias = prof.alias.clone().unwrap_or_default();
                            if ui.text_edit_singleline(&mut alias).changed() {
                                prof.alias = if alias.trim().is_empty() {
                                    None
                                } else {
                                    Some(alias)
                                };
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Low Battery Threshold (%):");
                            ui.add(
                                egui::DragValue::new(&mut prof.low_battery_threshold)
                                    .range(5..=95)
                                    .suffix("%"),
                            );
                        });
                        ui.checkbox(
                            &mut prof.mute_new_default_only,
                            "Mute new default output on disconnect",
                        );
                        ui.checkbox(
                            &mut prof.pause_media_on_disconnect,
                            "Pause media on disconnect",
                        );
                        ui.checkbox(
                            &mut prof.notify_on_disconnect,
                            "Show desktop notification on disconnect",
                        );

                        ui.horizontal(|ui| {
                            if ui.button("Save Profile").clicked() {
                                {
                                    let mut cfg = app.config.lock().unwrap();
                                    cfg.upsert_profile(dev_id.clone(), prof.clone());
                                    let _ = cfg.save();
                                }
                                app.monitor.lock().unwrap().current_profile = Some(prof.clone());
                                st.editing_profile = Some(prof.clone());
                                st.status_msg = Some((true, "Profile saved.".to_string()));
                            }
                            if ui.button("Reset to Default").clicked() {
                                st.editing_profile = Some(DeviceProfile::default());
                                st.status_msg =
                                    Some((true, "Profile reset to default.".to_string()));
                            }
                            if ui.button("Export JSON").clicked() {
                                let exported = {
                                    let cfg = app.config.lock().unwrap();
                                    cfg.export_profile_json(&dev_id)
                                };
                                match exported {
                                    Ok(json) => {
                                        st.export_json = json;
                                        st.status_msg = Some((
                                            true,
                                            "Exported profile JSON below.".to_string(),
                                        ));
                                    }
                                    Err(e) => st.status_msg = Some((false, e)),
                                }
                            }
                        });

                        if !st.export_json.is_empty() {
                            ui.label("Exported Profile JSON:");
                            ui.text_edit_multiline(&mut st.export_json);
                        }

                        ui.collapsing("Import Profile JSON", |ui| {
                            ui.text_edit_multiline(&mut st.import_json);
                            if ui.button("Validate & Import").clicked() {
                                let imported = {
                                    let mut cfg = app.config.lock().unwrap();
                                    cfg.import_profile_json(dev_id.clone(), &st.import_json)
                                };
                                match imported {
                                    Ok(imported) => {
                                        {
                                            let cfg = app.config.lock().unwrap();
                                            let _ = cfg.save();
                                        }
                                        st.editing_profile = Some(imported);
                                        st.status_msg =
                                            Some((true, "Profile imported and saved.".to_string()));
                                    }
                                    Err(e) => st.status_msg = Some((false, e)),
                                }
                            }
                        });

                        if let Some((ok, ref msg)) = st.status_msg {
                            ui.colored_label(if ok { SUCCESS_COLOR } else { DANGER_COLOR }, msg);
                        }
                    });
                }
            });
        });
    }
}
