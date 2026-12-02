use crate::audio::AudioAutoMuteMonitor;
use crate::config::Config;
use std::sync::{Arc, Mutex};
use std::thread;
use tray_icon::TrayIconBuilder;

pub struct TrayManager;

pub enum TrayCommand {
    ShowWindow,
    HideWindow,
    Quit,
}

impl TrayManager {
    pub fn spawn(
        _config: Arc<Mutex<Config>>,
        _monitor: Arc<Mutex<AudioAutoMuteMonitor>>,
        _tx: std::sync::mpsc::Sender<TrayCommand>,
        _rx: std::sync::mpsc::Receiver<TrayCommand>,
    ) {
        thread::spawn(move || {
            Self::run(_tx, _rx);
        });
    }

    fn run(
        _tx: std::sync::mpsc::Sender<TrayCommand>,
        _rx: std::sync::mpsc::Receiver<TrayCommand>,
    ) {
        let icon = Self::create_icon();
        let _tray = TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip("Audio Guardian Rust")
            .build();

        loop {
            thread::sleep(std::time::Duration::from_millis(500));
        }
    }

    fn create_icon() -> tray_icon::Icon {
        let mut pixels = Vec::new();
        for _ in 0..16 * 16 {
            pixels.extend_from_slice(&[0, 122, 204, 255]);
        }
        tray_icon::Icon::from_rgba(pixels, 16, 16).unwrap()
    }
}
