use audio_auto_mute_rust::audio::{AudioAutoMuteMonitor, check_hotkey, start_hotkey_polling};
use audio_auto_mute_rust::cli::Cli;
use audio_auto_mute_rust::config::Config;
use audio_auto_mute_rust::logger::setup_logger;
use audio_auto_mute_rust::ui::{AudioGuardianApp, tray::TrayManager};
use audio_auto_mute_rust::updater::check_and_notify;
use clap::Parser;
use eframe::egui;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows::Win32::Media::Audio::IMMDeviceEnumerator;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::Console::SetConsoleCtrlHandler;

static SHUTDOWN: AtomicBool = AtomicBool::new(false);

fn main() {
    // Initialize COM in apartment-threaded mode before any COM calls.
    // Apartment-threaded initialization is required for winit/egui and COM
    // audio APIs on the same thread.
    unsafe {
        let _ = CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
    }

    // Parse CLI
    let cli = Cli::parse();

    // Load config
    let mut config = Config::load();
    cli.apply_to_config(&mut config);

    // Setup logging
    setup_logger(&config.log_level, config.log_file.as_deref());

    // Check for updates (non-blocking)
    let _ = check_and_notify(env!("CARGO_PKG_VERSION"));

    if cli.gui {
        run_gui(config, cli);
    } else if cli.list_devices {
        run_list_devices();
    } else if cli.test_mute {
        let result = audio_auto_mute_rust::audio::mute::run_test_mute();
        unsafe {
            CoUninitialize();
        }
        std::process::exit(if result { 0 } else { 1 });
    } else if cli.battery {
        run_battery_query(&config);
        unsafe {
            CoUninitialize();
        }
    } else {
        run_headless(config, cli);
        unsafe {
            CoUninitialize();
        }
    }
}

fn run_gui(config: Config, cli: Cli) {
    let enumerator = match unsafe {
        CoCreateInstance(
            &windows::Win32::Media::Audio::MMDeviceEnumerator,
            None,
            CLSCTX_ALL,
        )
    } {
        Ok(e) => e,
        Err(e) => {
            tracing::error!("Failed to create device enumerator: {}", e);
            return;
        }
    };

    let config = Arc::new(Mutex::new(config));
    let config_arc = Arc::clone(&config);
    let monitor = Arc::new(Mutex::new(match AudioAutoMuteMonitor::new_from_enumerator(
        &config.lock().unwrap(),
        enumerator,
        config_arc,
    ) {
        Ok(m) => m,
        Err(e) => {
            tracing::error!("Failed to create monitor: {}", e);
            return;
        }
    }));

    monitor.lock().unwrap().initialize_state();

    // Start global hotkey polling (Ctrl+Alt+M)
    let _hotkey_handle = start_hotkey_polling();

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([700.0, 600.0])
            .with_min_inner_size([500.0, 400.0])
            .with_title("Audio Guardian Rust"),
        ..Default::default()
    };

    let config_clone = Arc::clone(&config);
    let monitor_clone = Arc::clone(&monitor);
    let cli_clone = cli;
    let tray_manager = TrayManager::new(monitor_clone.clone());
    tray_manager.spawn();

    let _ = eframe::run_native(
        "Audio Guardian Rust",
        native_options,
        Box::new(move |cc| {
            let app = AudioGuardianApp::new(cc, config_clone, monitor_clone, cli_clone);
            Ok(Box::new(app))
        }),
    );
}

fn run_list_devices() {
    let enumerator = match get_enumerator() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Failed to create device enumerator: {}", e);
            return;
        }
    };
    audio_auto_mute_rust::audio::devices::print_devices_summary(&enumerator);
}

fn run_battery_query(config: &Config) {
    let target_names = config
        .earphone_device_name
        .as_ref()
        .map(|n| vec![n.clone()]);
    match audio_auto_mute_rust::battery::query::query_bluetooth_battery(target_names.as_deref()) {
        Ok(info) => {
            audio_auto_mute_rust::battery::monitor::print_battery_summary(
                &info,
                config.earphone_device_name.as_deref(),
            );
        }
        Err(e) => {
            eprintln!("Failed to query battery: {}", e);
        }
    }
}

fn run_headless(config: Config, _cli: Cli) {
    let config = Arc::new(Mutex::new(config));
    let enumerator = match get_enumerator() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Failed to create device enumerator: {}", e);
            return;
        }
    };

    let mut monitor = match AudioAutoMuteMonitor::new_from_enumerator(
        &config.lock().unwrap(),
        enumerator,
        Arc::new(Mutex::new(config.lock().unwrap().clone())),
    ) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to create monitor: {}", e);
            return;
        }
    };

    monitor.initialize_state();

    let poll_interval = {
        let cfg = config.lock().unwrap();
        Duration::from_secs_f64(cfg.poll_interval_secs)
    };

    // Register console control handler for clean shutdown
    unsafe {
        let _ = SetConsoleCtrlHandler(Some(Some(ctrl_handler)), true);
    }

    println!("\n{}", monitor.format_status_display());
    println!("Audio Auto-Mute Guardian is running. Press Ctrl+C to stop.\n");

    loop {
        if SHUTDOWN.load(Ordering::SeqCst) {
            break;
        }

        if check_hotkey()
            && let Err(e) = monitor.handle_hotkey()
        {
            eprintln!("Hotkey toggle error: {}", e);
        }

        if let Err(e) = monitor.heartbeat_check() {
            audio_auto_mute_rust::logger::debug(&format!("Heartbeat note: {}", e));
        }

        std::thread::sleep(poll_interval);
    }

    println!("\nStopping audio monitor...");
    println!("Cleaning up resources...");
    println!("Audio monitor stopped cleanly.");
}

unsafe extern "system" fn ctrl_handler(_ctrl_type: u32) -> windows::Win32::Foundation::BOOL {
    SHUTDOWN.store(true, Ordering::SeqCst);
    windows::Win32::Foundation::BOOL(1)
}

fn get_enumerator() -> Result<IMMDeviceEnumerator, windows::core::Error> {
    unsafe {
        CoCreateInstance(
            &windows::Win32::Media::Audio::MMDeviceEnumerator,
            None,
            CLSCTX_ALL,
        )
    }
}
