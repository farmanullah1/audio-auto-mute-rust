use audio_auto_mute_rust::audio::{AudioAutoMuteMonitor, check_hotkey, start_hotkey_polling};
use audio_auto_mute_rust::cli::Cli;
use audio_auto_mute_rust::config::Config;
use audio_auto_mute_rust::logger::setup_logger;
use audio_auto_mute_rust::ui::AudioGuardianApp;
use audio_auto_mute_rust::updater::check_and_notify;
use clap::Parser;
use eframe::egui;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE};
use windows::Win32::Media::Audio::IMMDeviceEnumerator;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::Console::SetConsoleCtrlHandler;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, SW_RESTORE, SetForegroundWindow, ShowWindow,
};
use windows::core::w;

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
        let _instance_guard = match acquire_single_instance() {
            Ok(guard) => guard,
            Err(msg) => {
                eprintln!("{}", msg);
                unsafe { CoUninitialize() };
                return;
            }
        };
        run_gui(config, cli);
        unsafe {
            CoUninitialize();
        }
    } else if cli.list_devices {
        run_list_devices();
        unsafe {
            CoUninitialize();
        }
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
        let _instance_guard = match acquire_single_instance() {
            Ok(guard) => guard,
            Err(msg) => {
                eprintln!("{}", msg);
                unsafe { CoUninitialize() };
                return;
            }
        };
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
    let shutdown = Arc::new(AtomicBool::new(false));
    let worker_shutdown = Arc::clone(&shutdown);
    let worker_monitor = Arc::clone(&monitor);
    let poll_interval = {
        let cfg = config.lock().unwrap();
        Duration::from_secs_f64(cfg.poll_interval_secs.max(0.25))
    };

    let worker_handle = std::thread::Builder::new()
        .name("audio-monitor-worker".to_string())
        .spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
            while !worker_shutdown.load(Ordering::SeqCst) {
                if check_hotkey()
                    && let Ok(mon) = worker_monitor.lock()
                    && let Err(e) = mon.handle_hotkey()
                {
                    tracing::warn!("Hotkey toggle error: {}", e);
                }

                if let Ok(mut mon) = worker_monitor.lock()
                    && let Err(e) = mon.heartbeat_check()
                {
                    audio_auto_mute_rust::logger::debug(&format!("Heartbeat note: {}", e));
                }

                let step = Duration::from_millis(200);
                let mut slept = Duration::ZERO;
                while slept < poll_interval && !worker_shutdown.load(Ordering::SeqCst) {
                    std::thread::sleep(step.min(poll_interval - slept));
                    slept += step;
                }
            }
            unsafe {
                CoUninitialize();
            }
        })
        .ok();

    let app_shutdown = Arc::clone(&shutdown);
    let _ = eframe::run_native(
        "Audio Guardian Rust",
        native_options,
        Box::new(move |cc| {
            let app =
                AudioGuardianApp::new(cc, config_clone, monitor_clone, cli_clone, app_shutdown);
            Ok(Box::new(app))
        }),
    );

    shutdown.store(true, Ordering::SeqCst);
    if let Some(handle) = worker_handle {
        let _ = handle.join();
    }
}

struct SingleInstanceGuard(HANDLE);

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

fn acquire_single_instance() -> Result<SingleInstanceGuard, String> {
    let handle = unsafe { CreateMutexW(None, false, w!("Local\\AudioGuardianRustSingleInstance")) }
        .map_err(|e| format!("Failed to create single-instance mutex: {}", e))?;

    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe {
            let _ = CloseHandle(handle);
            if let Ok(hwnd) = FindWindowW(None, w!("Audio Guardian Rust"))
                && !hwnd.0.is_null()
            {
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
            }
        }
        return Err(
            "Audio Guardian Rust is already running. Brought existing window to front if visible."
                .to_string(),
        );
    }

    Ok(SingleInstanceGuard(handle))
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
