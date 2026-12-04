//! History view – timestamped event history with filters and battery history chart.

use crate::audio::AudioEventType;
use crate::ui::AudioGuardianApp;
use crate::ui::theme::{DANGER_COLOR, MUTED_COLOR, PRIMARY_COLOR, SUCCESS_COLOR, WARNING_COLOR};
use eframe::egui;

pub struct HistoryView;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum EventFilter {
    #[default]
    All,
    Connection,
    Audio,
    Battery,
    Protection,
}

impl EventFilter {
    fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Connection => "Connection",
            Self::Audio => "Mute / Restore",
            Self::Battery => "Battery / Charging",
            Self::Protection => "Pause / Resume",
        }
    }

    fn matches(self, kind: &AudioEventType) -> bool {
        match self {
            Self::All => true,
            Self::Connection => matches!(
                kind,
                AudioEventType::Disconnected | AudioEventType::Reconnected
            ),
            Self::Audio => matches!(kind, AudioEventType::Muted | AudioEventType::Unmuted),
            Self::Battery => matches!(
                kind,
                AudioEventType::LowBatteryWarning
                    | AudioEventType::ChargingStarted
                    | AudioEventType::ChargingStopped
            ),
            Self::Protection => matches!(
                kind,
                AudioEventType::ProtectionPaused | AudioEventType::ProtectionResumed
            ),
        }
    }
}

fn event_badge(kind: &AudioEventType) -> (&'static str, egui::Color32) {
    match kind {
        AudioEventType::Muted => ("MUTED", WARNING_COLOR),
        AudioEventType::Unmuted => ("RESTORED", SUCCESS_COLOR),
        AudioEventType::Disconnected => ("DISCONNECTED", DANGER_COLOR),
        AudioEventType::Reconnected => ("RECONNECTED", SUCCESS_COLOR),
        AudioEventType::ChargingStarted => ("CHARGING", PRIMARY_COLOR),
        AudioEventType::ChargingStopped => ("UNPLUGGED", MUTED_COLOR),
        AudioEventType::LowBatteryWarning => ("LOW BATTERY", WARNING_COLOR),
        AudioEventType::ProtectionPaused => ("PAUSED", WARNING_COLOR),
        AudioEventType::ProtectionResumed => ("RESUMED", SUCCESS_COLOR),
    }
}

impl HistoryView {
    pub fn show(app: &mut AudioGuardianApp, ctx: &egui::Context) {
        let filter_id = egui::Id::new("history_event_filter");
        let mut filter = ctx
            .data_mut(|d| d.get_temp::<EventFilter>(filter_id))
            .unwrap_or_default();

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Event & Battery History");
                ui.separator();

                let (events, samples) = {
                    let mon = app.monitor.lock().unwrap();
                    (mon.events.clone(), mon.battery_samples.clone())
                };

                // Battery History Chart with gap handling (>5 min gap breaks line)
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.heading(format!(
                        "Battery History ({} samples, bounded at 1000)",
                        samples.len()
                    ));
                    if samples.is_empty() {
                        ui.label(
                            egui::RichText::from(
                                "No valid battery readings recorded yet. Unknown readings are omitted.",
                            )
                            .color(MUTED_COLOR),
                        );
                    } else {
                        use egui_plot::{Line, Plot, PlotPoints};
                        let first_ts = samples.front().unwrap().timestamp;
                        let mut segments: Vec<Vec<[f64; 2]>> = vec![Vec::new()];
                        let mut prev_ts = first_ts;

                        for s in &samples {
                            if (s.timestamp - prev_ts).num_seconds() > 300
                                && !segments.last().unwrap().is_empty()
                            {
                                segments.push(Vec::new());
                            }
                            let mins_since_start =
                                (s.timestamp - first_ts).num_seconds() as f64 / 60.0;
                            segments.last_mut().unwrap().push([mins_since_start, s.percent]);
                            prev_ts = s.timestamp;
                        }

                        Plot::new("history_battery_plot")
                            .view_aspect(2.8)
                            .include_y(0.0)
                            .include_y(100.0)
                            .x_axis_label("Minutes since first sample")
                            .y_axis_label("Battery (%)")
                            .show(ui, |plot_ui| {
                                for (idx, seg) in segments.into_iter().enumerate() {
                                    if !seg.is_empty() {
                                        let pts: PlotPoints = seg.into_iter().collect();
                                        let name = if idx == 0 {
                                            "Battery %"
                                        } else {
                                            "Battery % (resumed)"
                                        };
                                        plot_ui.line(Line::new(pts).name(name));
                                    }
                                }
                            });
                    }
                });

                ui.separator();

                // Filter bar + Clear button
                ui.horizontal_wrapped(|ui| {
                    ui.label("Filter:");
                    for candidate in [
                        EventFilter::All,
                        EventFilter::Connection,
                        EventFilter::Audio,
                        EventFilter::Battery,
                        EventFilter::Protection,
                    ] {
                        ui.selectable_value(&mut filter, candidate, candidate.label());
                    }
                    if ui.button("Clear History").clicked() {
                        let mut mon = app.monitor.lock().unwrap();
                        mon.events.clear();
                        mon.battery_samples.clear();
                        mon.battery_history.clear();
                    }
                });

                ui.separator();

                let filtered: Vec<_> = events
                    .iter()
                    .rev()
                    .filter(|e| filter.matches(&e.event_type))
                    .collect();

                if filtered.is_empty() {
                    ui.label(
                        egui::RichText::from("No matching events recorded yet.").color(MUTED_COLOR),
                    );
                } else {
                    for ev in filtered {
                        let (badge, color) = event_badge(&ev.event_type);
                        let time_str = ev.wall_time.format("%H:%M:%S").to_string();
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new(time_str).monospace().small());
                            ui.colored_label(color, format!("[{}]", badge));
                            if let Some(ref dev) = ev.device_name {
                                ui.label(egui::RichText::new(dev).strong());
                            }
                            ui.label(&ev.reason);
                        });
                    }
                }
            });
        });

        ctx.data_mut(|d| d.insert_temp(filter_id, filter));
    }
}
