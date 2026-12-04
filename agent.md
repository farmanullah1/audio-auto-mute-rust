# agent.md

# 1. Project Overview

## App name
Audio Guardian Rust (`audio-auto-mute-rust`)

## One-line description
Windows application that automatically mutes laptop speakers when wireless earphones disconnect (low battery), and restores audio when they reconnect or start charging.

## Long description
Audio Guardian Rust monitors Bluetooth wireless earphone battery levels and connection state using Windows Core Audio (IMMDeviceEnumerator / IAudioEndpointVolume COM interfaces) and Bluetooth battery properties (cfgmgr32). When earphones disconnect, it mutes the default playback device (optionally all non-earphone outputs), sends a desktop toast notification, and can pause media. When earphones reconnect or charging begins, it restores the previous mute state. The app runs in GUI mode (eframe/egui) or headless CLI mode, with system tray support, per-device profiles, quiet-hours scheduling, a global hotkey (Ctrl+Alt+M), app-specific process mute, battery-history graphing, and a GitHub-based auto-updater.

## Problem it solves / target users
Laptop users with wireless earphones who want their system audio automatically muted when earphones disconnect (to prevent audio blasting from laptop speakers) and restored when earphones reconnect or when the laptop is plugged in/charging. Target users are Windows 10/11 laptop owners who use Bluetooth earbuds/headphones.

## Current stage
MVP / production-ready v2.0.0. Released on GitHub with installer binaries. CI pipeline configured but observed failing due to working-directory path issue (see section 9).

## Repo layout at a glance
```
Audio Guardian Rust/
├── .github/workflows/ci.yml     # GitHub Actions CI: build, test, release on tag
├── assets/                      # SVG images for README (status-dashboard, settings-view, architecture)
├── src/                         # Rust source code
│   ├── main.rs                  # Binary entry point; CLI dispatch; GUI/headless modes
│   ├── lib.rs                   # Library root; module declarations + re-exports
│   ├── cli.rs                   # clap CLI argument parsing + Config overrides
│   ├── config.rs                # Config struct, persistence (JSON), validation, startup registry
│   ├── logger.rs                # tracing_subscriber setup (console + optional file)
│   ├── notifications.rs         # Windows toast via PowerShell + media pause key event
│   ├── updater.rs               # GitHub releases auto-updater (check + download/apply)
│   ├── audio/                   # Audio endpoint control layer
│   │   ├── mod.rs               # Module re-exports
│   │   ├── callbacks.rs         # Core state-machine logic: disconnect/reconnect/heartbeat/hotkey
│   │   ├── devices.rs           - IMMDeviceEnumerator / IAudioEndpointVolume COM wrapper
│   │   ├── hotkey.rs            - Global hotkey polling (Ctrl+Alt+M via GetAsyncKeyState)
│   │   ├── mute.rs              - mute_endpoint / restore_endpoint / run_test_mute
│   │   └── session_mute.rs      - App-specific mute via IAudioSessionManager2 / ISimpleAudioVolume
│   ├── battery/                 # Bluetooth battery monitoring layer
│   │   ├── mod.rs               # Module re-exports
│   │   ├── monitor.rs           - EarphoneBatteryInfo struct + formatting helpers
│   │   └── query.rs             - cfgmgr32 Bluetooth battery property query (CM_* APIs)
│   └── ui/                      # GUI layer (eframe/egui)
│       ├── mod.rs               # Module re-exports
│       ├── app.rs               - AudioGuardianApp (eframe::App), theme switching
│       ├── status.rs            - StatusView: dashboard, battery graph, cards
│       ├── settings.rs          - SettingsView: all config fields + auto-updater button
│       ├── tray.rs              - System tray icon (static icon, tooltip only)
│       └── mod.rs               # Module declarations
├── Cargo.toml                   # Manifest: Rust 2024 edition, deps listed below
├── Cargo.lock                   # Locked dependency versions
├── .gitignore                   # Ignores target/, Cargo.lock
└── README.md                    # User-facing docs, feature table, install instructions
```

# 2. Tech Stack

| Category | Technology | Version | Notes |
|----------|-----------|---------|-------|
| Language | Rust | 2024 edition | `edition = "2024"` |
| Build system / package manager | cargo | bundled with Rust toolchain | `cargo check`, `cargo test`, `cargo build --release` |
| GUI framework | eframe / egui | 0.31 | Immediate-mode GUI for desktop window |
| Plotting | egui_plot | 0.31 | Battery history line chart in Status view |
| System tray | tray-icon | 0.11 | Static blue icon + tooltip |
| CLI argument parsing | clap | 4 (derive) | Flags: --gui, --list-devices, --test-mute, --battery, etc. |
| Serialization | serde / serde_json | 1 | Config struct (de)serialization to JSON |
| Logging | tracing / tracing-subscriber | 0.1 / 0.3 | EnvFilter; console + optional file layer; local-time RFC 3339 |
| Windows API | windows crate | 0.59 | Extensive feature flags (COM, audio endpoints, registry, ToolHelp, notifications, input) |
| Config dirs | directories | 5 | `%APPDATA%\Audio Guardian Rust\config.json` |
| UUID | uuid | 1 (v4) | Declared but appears unused |
| Date/time | chrono | 0.4 (serde) | Quiet-hours time comparison |
| Async runtime | tokio | 1 (rt, time, macros) | Declared but appears unused |
| Testing | Built-in `#[cfg(test)]` | — | 4 unit tests in config.rs |
| Linting / formatting | None configured | — | No `clippy` or `fmt` config in Cargo.toml or CI |
| CI / CD | GitHub Actions | windows-latest | Builds, tests, uploads artifact, creates release on tag |
| Installer | None (raw EXE) | — | Users download `audio-auto-mute-rust.exe` directly from releases |
| Code signing | None | — | No signing; may trigger Windows SmartScreen |
| Styling | None (native egui) | — | egui default visuals; dark/light/system theme toggle |
| State management | None (in-memory structs + Arc<Mutex<>>) | — | Config and Monitor shared via Arc<Mutex<...>> |
| Data fetching | None (PowerShell subprocess calls) | — | Toast notifications and updater invoke `powershell.exe` |
| Third-party services | GitHub Releases API | — | Auto-updater checks `api.github.com/repos/.../releases/latest` |

# 3. Architecture

## High-level diagram (Mermaid)
```mermaid
flowchart TD
    CLI[main.rs: CLI parsing] -->|--gui| GUI[src/ui/app.rs: AudioGuardianApp]
    CLI -->|headless| HL[src/main.rs: run_headless loop]
    GUI --> STATUS[src/ui/status.rs: StatusView]
    GUI --> SETTINGS[src/ui/settings.rs: SettingsView]
    GUI --> TRAY[src/ui/tray.rs: tray icon]
    GUI --> MON[src/audio/callbacks.rs: AudioAutoMuteMonitor]
    HL --> MON
    MON --> AUDIO[src/audio/devices.rs: COM endpoints]
    MON --> MUTE[src/audio/mute.rs: mute/restore]
    MON --> SESS[src/audio/session_mute.rs: app-specific mute]
    MON --> HOTKEY[src/audio/hotkey.rs: Ctrl+Alt+M polling]
    MON --> BATT[src/battery/query.rs: cfgmgr32 battery query]
    MON --> NOTIF[src/notifications.rs: toast + media pause]
    MON --> CFG[src/config.rs: JSON persistence]
    CFG --> REG[Windows Registry: HKCU\...\Run start-on-boot]
    UPD[src/updater.rs: auto-updater] -->|PowerShell| GH[GitHub Releases API]
    LOGGER[src/logger.rs: tracing] --> CONSOLE[stdout]
    LOGGER --> FILE[optional log file]
```

## Key architectural patterns
- **Binary entry point** (`src/main.rs`): initializes COM (`CoInitializeEx`), parses CLI, loads config, sets up logging, checks for updates, then dispatches to GUI or headless mode.
- **Library root** (`src/lib.rs`): declares all public modules and re-exports commonly used types.
- **Shared-state pattern**: `Config` and `AudioAutoMuteMonitor` are wrapped in `Arc<Mutex<...>>` and shared between main thread, GUI event loop, and hotkey polling thread.
- **State-machine monitor** (`src/audio/callbacks.rs`): `AudioAutoMuteMonitor` tracks earphone connection state (`was_earphone_active_or_default`), default device ID, saved mute states, and battery info. `process_state_transition` implements three cases: disconnect (mute), manual device switch (no mute), reconnect (restore).
- **Polling loop**: headless mode polls `heartbeat_check()` every `poll_interval_secs` (default 1.0s); GUI repaints every 500ms.
- **COM initialization**: `CoInitializeEx(COINIT_MULTITHREADED)` at process start; `CoUninitialize` on exit paths.
- **Configuration persistence**: JSON file at `%APPDATA%\Audio Guardian Rust\config.json`; `Config::load()` reads + validates; `Config::save()` writes.

## Where business logic lives vs UI vs data layer
- **Business logic**: `src/audio/callbacks.rs` (`AudioAutoMuteMonitor`) — state transitions, mute/restore decisions, quiet-hours gating, charging-awareness, hotkey handling.
- **UI layer**: `src/ui/` (eframe/egui) — `app.rs` (shell), `status.rs` (dashboard + graph), `settings.rs` (all config fields), `tray.rs` (tray icon).
- **Data layer**: `src/config.rs` (JSON persistence), `src/logger.rs` (tracing), `src/notifications.rs` (toast/PowerShell), `src/updater.rs` (GitHub API/PowerShell).
- **Hardware abstraction**: `src/audio/devices.rs` (COM endpoints), `src/battery/query.rs` (cfgmgr32 battery properties).

## Entry points
- `src/main.rs` `fn main()` — binary entry; dispatches based on CLI flags.
- `src/lib.rs` — library root for tests and potential crate consumers.
- CLI flags (`src/cli.rs`): `--gui`, `--list-devices`, `--test-mute`, `--battery`, `--device`, `--device-id`, `--restore`, `--pause-media`, `--notify`, `--no-notify`, `--safe-volume`, `--mute-all`, `--no-battery`, `--battery-interval`, `--log-level`, `--debug`, `--log-file`.

# 4. Features (Current)

## 4.1 Auto-mute on earphone disconnect
- **Summary**: When tracked wireless earphones disconnect, mutes the default playback device (or all non-earphone outputs) and sends a desktop notification.
- **User-facing behavior**: Audio is silenced on laptop speakers when earphones disconnect; restored on reconnect.
- **Files**: `src/audio/callbacks.rs` (`process_state_transition` CASE 1), `src/audio/mute.rs` (`mute_endpoint`, `restore_endpoint`), `src/notifications.rs` (`show_desktop_notification`, `trigger_media_pause`).
- **Depends on**: Windows Core Audio `IAudioEndpointVolume`, `IMMDeviceEnumerator`; `cfgmgr32` for battery.
- **Edge cases / limitations**: Only triggers if earphones were previously active/default; manual device switch while earphones connected is treated as Scenario B (no mute); requires correct device name/ID or auto-detection via keywords.
- **Status**: ✅ Working

## 4.2 Auto-unmute on earphone reconnect
- **Summary**: Restores previous mute state and volume when earphones reconnect as default device.
- **User-facing behavior**: Speakers unmute when earphones come back.
- **Files**: `src/audio/callbacks.rs` (`process_state_transition` CASE 3), `src/audio/mute.rs` (`restore_endpoint`).
- **Depends on**: `SavedDeviceState` hash map tracking previous mute/volume per device.
- **Edge cases / limitations**: `restore_on_earphone_reconnect` config must be enabled; volume cap restoration attempted but errors silently ignored.
- **Status**: ✅ Working

## 4.3 Battery monitoring
- **Summary**: Queries Bluetooth earphone battery percentage via cfgmgr32 device properties; tracks left/right/case/overall and charging status.
- **User-facing behavior**: Battery percentages shown in GUI status card and headless output; low-battery warnings logged.
- **Files**: `src/battery/query.rs` (`query_bluetooth_battery`), `src/battery/monitor.rs` (`EarphoneBatteryInfo`), `src/audio/callbacks.rs` (`refresh_battery`, `check_low_battery_warnings`).
- **Depends on**: `cfgmgr32.dll` COM-like APIs (`CM_Get_Device_ID_List_SizeW`, `CM_Get_Device_ID_ListW`, `CM_Locate_DevNodeW`, `CM_Get_DevNode_PropertyW`).
- **Edge cases / limitations**: Only discovers devices with `BTHENUM\`, `BTHLE\`, or `BTH\` device ID prefixes; left/right/case classification relies on name/ID string matching ("left", "right", "case"); if no match, falls back to `overall`; battery history capped at 100 samples.
- **Status**: ✅ Working

## 4.4 Low-battery warnings
- **Summary**: Warns (via tracing logger) when any battery level drops below threshold; de-duplicates warnings with 5% hysteresis.
- **User-facing behavior**: Warning log lines when earbud/case battery is low.
- **Files**: `src/audio/callbacks.rs` (`check_low_battery_warnings`), `src/config.rs` (`low_battery_threshold`, `low_battery_warning_enabled`).
- **Edge cases / limitations**: Only fires when `info.is_live` is true; warns only to logger, not to GUI toast (inconsistent with disconnect notifications).
- **Status**: ✅ Working (partial — logger only, no toast)

## 4.5 GUI (eframe/egui)
- **Summary**: Desktop window with Status and Settings views, menu bar, theme switcher.
- **User-facing behavior**: View status dashboard, edit all config fields, check for updates, test mute.
- **Files**: `src/ui/app.rs`, `src/ui/status.rs`, `src/ui/settings.rs`, `src/ui/tray.rs`.
- **Edge cases / limitations**: Tray icon is static (no menu, no show/hide window from tray); no minimize-to-tray; window size fixed defaults.
- **Status**: ✅ Working

## 4.6 Headless / CLI mode
- **Summary**: Runs without a window, polls in a loop, prints status to stdout.
- **User-facing behavior**: `audio-auto-mute-rust.exe` runs in background; Ctrl+C to stop.
- **Files**: `src/main.rs` (`run_headless`).
- **Edge cases / limitations**: Console Ctrl handler sets `SHUTDOWN` atomic; hotkey polling also active in headless mode.
- **Status**: ✅ Working

## 4.7 System tray
- **Summary**: Places a blue square icon in the Windows system tray with tooltip.
- **User-facing behavior**: Icon visible in tray; no interactive menu (click does nothing).
- **Files**: `src/ui/tray.rs` (`spawn_tray`, `create_icon`).
- **Depends on**: `tray-icon` crate.
- **Edge cases / limitations**: Icon is a hardcoded 32x32 blue square; no menu items; cannot show/hide the main window from tray; `spawn_tray` is declared in `ui/mod.rs` but does not appear to be called from `main.rs` (⚠️ UNCLEAR — verify whether tray actually appears).
- **Status**: ⚠️ Partial (icon created but no interactivity; call site unclear)

## 4.8 Start on boot
- **Summary**: Writes/removes `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` registry value pointing to the EXE.
- **User-facing behavior**: App launches automatically at Windows login when enabled.
- **Files**: `src/config.rs` (`enable_start_on_boot`, `disable_start_on_boot`), `src/ui/settings.rs` (checkbox).
- **Edge cases / limitations**: Requires write access to HKCU (standard user OK); path escaping uses `\\` doubling.
- **Status**: ✅ Working

## 4.9 Quiet hours
- **Summary**: Skips auto-mute during configured HH:MM time range (supports overnight ranges like 22:00–07:00).
- **User-facing behavior**: Auto-mute suppressed during quiet hours.
- **Files**: `src/config.rs` (`is_quiet_hours`, `quiet_hours_*` fields), `src/audio/callbacks.rs` (quiet-hours check in `process_state_transition`), `src/ui/settings.rs` (UI fields).
- **Edge cases / limitations**: Time comparison uses string comparison of "HH:MM" (works for zero-padded 24h format); validation exists but format not strictly enforced in UI text input.
- **Status**: ✅ Working

## 4.10 Global hotkey
- **Summary**: `Ctrl+Alt+M` toggles mute on the default playback device.
- **User-facing behavior**: Pressing the hotkey mutes/unmutes default audio and shows a toast.
- **Files**: `src/audio/hotkey.rs` (`start_hotkey_polling`, `check_hotkey`, `toggle_default_mute`), `src/main.rs` (calls in GUI and headless loops).
- **Depends on**: `GetAsyncKeyState` Win32 API polled every 100ms.
- **Edge cases / limitations**: Polling-based (not registered hotkey), so it may miss very fast presses; works in both GUI and headless modes.
- **Status**: ✅ Working

## 4.11 Per-device profiles
- **Summary**: Different settings (threshold, volume cap, mute/notify/pause) per tracked earphone device ID.
- **User-facing behavior**: Profile settings override global config for a specific device.
- **Files**: `src/config.rs` (`DeviceProfile`, `profiles` HashMap, `get_profile_for_device`), `src/audio/callbacks.rs` (effective_* methods).
- **Edge cases / limitations**: Profiles UI not exposed in settings (only in code/config JSON); `current_profile` resolved lazily on first state transition.
- **Status**: ✅ Working (code only, no UI for creating/editing profiles)

## 4.12 Charging awareness
- **Summary**: If charging starts while in standby (earphones disconnected), auto-unmutes audio.
- **User-facing behavior**: Audio restored when laptop is plugged in while earphones are away.
- **Files**: `src/audio/callbacks.rs` (`heartbeat_check` charging block).
- **Edge cases / limitations**: Uses `charging_overall` OR any left/right/case charging flag; requires battery monitoring enabled.
- **Status**: ✅ Working

## 4.13 App-specific mute
- **Summary**: Mutes/unmutes specific processes (by executable name) on disconnect/reconnect using `ISimpleAudioVolume` per audio session.
- **User-facing behavior**: Chrome/Spotify/etc. muted when earphones disconnect, restored on reconnect.
- **Files**: `src/audio/session_mute.rs` (`mute_processes`, `mute_session_by_process`, `are_processes_muted`), `src/audio/callbacks.rs` (calls in CASE 1 and CASE 3).
- **Depends on**: `IAudioSessionManager2`, `IAudioSessionEnumerator`, `IAudioSessionControl2`, `ISimpleAudioVolume`, ToolHelp32 for process name lookup.
- **Edge cases / limitations**: Process name matching is case-insensitive exact match; `are_processes_muted` declared but unused; errors from individual process mute are collected but only the last error is returned.
- **Status**: ✅ Working

## 4.14 Battery history graph
- **Summary**: Plots battery percentage over time (last 100 samples) in the Status view.
- **User-facing behavior**: Line chart of battery drain visible in GUI.
- **Files**: `src/audio/callbacks.rs` (history recording in `refresh_battery`), `src/ui/status.rs` (`egui_plot::Plot`).
- **Depends on**: `egui_plot` crate.
- **Edge cases / limitations**: History resets when `history_start` is nil; only 100 points retained; X-axis is elapsed seconds since first sample (not wall-clock time).
- **Status**: ✅ Working

## 4.15 Auto-updater
- **Summary**: Checks GitHub Releases API for a newer version; offers download and apply (downloads to temp, replaces running EXE, restarts).
- **User-facing behavior**: "Check for Updates" button in Settings; startup check logs result.
- **Files**: `src/updater.rs` (`check_for_updates`, `download_and_apply_update`, `check_and_notify`), `src/main.rs` (startup check), `src/ui/settings.rs` (button).
- **Depends on**: `powershell.exe` for HTTP requests and file replacement; GitHub unauthenticated API (rate-limited).
- **Edge cases / limitations**: Semver comparison is naive (no pre-release handling); download uses `Invoke-WebRequest` with 120s timeout; update replacement moves temp file over running EXE (may fail if file locked); no checksum/signature verification of downloaded EXE.
- **Status**: ✅ Working (partial — no signature verification)

## 4.16 File logging
- **Summary**: Optional file log output alongside console.
- **User-facing behavior**: `--log-file` or config `log_file` writes traces to disk.
- **Files**: `src/logger.rs` (`setup_logger`), `src/config.rs` (`log_file` field).
- **Edge cases / limitations**: If file open fails, falls back to console-only and logs a warning; log rotation not implemented.
- **Status**: ✅ Working

# 5. UI / UX

## Screen-by-screen inventory
| View | Purpose | File |
|------|---------|------|
| Status | Dashboard: armed/standby banner, earphone connection, battery progress bars, charging, battery history graph, default output, protection status, battery monitor, test mute button, back to settings | `src/ui/status.rs` |
| Settings | All configuration fields in a two-column grid, save button, auto-updater section, back to status | `src/ui/settings.rs` |
| (none) | No dedicated about, help, or device-picker screen | — |

## Component library / design system
- Native egui widgets only: `egui::ComboBox`, `egui::Checkbox`, `egui::DragValue`, `egui::TextEditSingleline`, `egui::ProgressBar`, `egui::Plot` (from egui_plot), `egui::RichText`, `egui::Color32`, `egui::Frame`, `egui::Grid`, `egui::ScrollArea`, `egui::CentralPanel`, `egui::TopBottomPanel`.
- No shared design-system crate; styling is inline per widget.

## Color palette
| Use | Hex | Source |
|-----|-----|--------|
| Armed (green) | #4CAF50 | `src/ui/status.rs:20` |
| Disconnected/standby (red) | #F44336 | `src/ui/status.rs:21` |
| Banner fill | green/red at 15% opacity | `src/ui/status.rs:29` |
| Saved config label | #4CAF50 (76,175,80) | `src/ui/settings.rs:278` |
| Window bg / panels | egui default dark/light | `egui::Visuals::dark()` / `light()` |

## Typography
- Default egui font (Segoe UI on Windows). Sizes: heading (~20), body (~14), small/weak helper text (~12).

## Spacing scale
- Grid spacing `[20.0, 10.0]` in settings; `inner_margin(8.0)` on banner frame; `corner_radius(4.0)` on frames.

## Layout patterns
- Two-column `egui::Grid` for settings (label | input + weak helper text below).
- `egui::CentralPanel` for main content; `egui::TopBottomPanel` for menu bar; `egui::Layout::bottom_up` for footer button.
- `egui::ScrollArea::vertical()` wraps the settings grid.

## Navigation model
- Two views: `View::Status` and `View::Settings` (enum in `src/ui/app.rs:10`).
- Switch via "Open Settings" / "Back to Status" buttons at bottom center.
- Menu bar: File > Quit; theme selector dropdown; version label; right-aligned Quit button.
- No stack, sidebar, or modal navigation.

## Accessibility notes
- No ARIA (native Windows desktop app, not web).
- Keyboard navigation relies on egui default focus traversal; no explicit shortcuts besides global hotkey.
- Contrast depends on egui theme; red/green banner colors used for status (color-only signaling; no text icon redundancy beyond the text label).
- No screen-reader labels.

## Responsiveness
- Fixed window min size `[500.0, 400.0]`, default `[700.0, 600.0]`; layouts use egui's automatic wrapping; no explicit breakpoints.

## Animations / transitions
- None beyond egui default reactive repaints (`request_repaint_after(500ms)`).

## Look and feel
- Native egui desktop application: dark theme by default (system-following option), utilitarian density, functional not polished. Red/green status banners, progress bars for battery, line chart for history. Feels like a system utility rather than a consumer product.

# 6. Data & State

## Data models

### `Config` (`src/config.rs:29`)
| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `earphone_device_name` | `Option<String>` | "RONiN ECLIPSE" | Friendly earphone name |
| `earphone_device_id` | `Option<String>` | GUID string | Endpoint ID for exact match |
| `mute_new_default_only` | `bool` | true | Mute only new default on disconnect |
| `mute_all_non_earphone_outputs` | `bool` | false | Mute all active outputs except earphones |
| `restore_on_earphone_reconnect` | `bool` | false | Restore previous mute on reconnect |
| `pause_media_on_disconnect` | `bool` | false | Send media pause key |
| `notify_on_disconnect` | `bool` | true | Show desktop toast |
| `safe_volume_cap` | `Option<u32>` | None | Max volume % when muting |
| `battery_monitoring_enabled` | `bool` | true | Poll Bluetooth battery |
| `battery_check_interval_secs` | `f64` | 30.0 | Polling interval seconds |
| `low_battery_warning_enabled` | `bool` | true | Warn on low battery |
| `low_battery_threshold` | `u32` | 20 | Low-battery % threshold |
| `log_level` | `String` | "INFO" | Tracing verbosity |
| `log_file` | `Option<String>` | None | Optional log file path |
| `poll_interval_secs` | `f64` | 1.0 | Headless poll interval |
| `theme` | `String` | "system" | system / light / dark |
| `start_on_boot` | `bool` | false | Auto-start registry |
| `quiet_hours_enabled` | `bool` | false | Suppress mute during quiet hours |
| `quiet_hours_start` | `String` | "22:00" | Quiet hours start HH:MM |
| `quiet_hours_end` | `String` | "07:00" | Quiet hours end HH:MM |
| `profiles` | `HashMap<String, DeviceProfile>` | empty | Per-device profiles |
| `app_specific_mute_enabled` | `bool` | false | Mute processes by name |
| `app_mute_processes` | `Vec<String>` | empty | Process name list |

### `DeviceProfile` (`src/config.rs:56`)
| Field | Type | Default |
|-------|------|---------|
| `name` | `String` | "Default" |
| `low_battery_threshold` | `u32` | 20 |
| `safe_volume_cap` | `Option<u32>` | None |
| `mute_new_default_only` | `bool` | true |
| `pause_media_on_disconnect` | `bool` | false |
| `notify_on_disconnect` | `bool` | true |

### `SavedDeviceState` (`src/config.rs:322`)
| Field | Type | Description |
|-------|------|-------------|
| `name` | `String` | Device friendly name |
| `previous_mute` | `bool` | Mute state before script action |
| `previous_vol` | `f32` | Volume scalar before action |
| `script_muted` | `bool` | Whether script performed the mute |
| `volume_reduced` | `bool` | Whether volume was capped |

### `EarphoneBatteryInfo` (`src/battery/monitor.rs:3`)
| Field | Type | Description |
|-------|------|-------------|
| `overall`, `left`, `right`, `case` | `Option<u32>` | Battery percentages |
| `charging_overall`, `charging_left`, `charging_right`, `charging_case` | `Option<bool>` | Charging state |
| `is_live` | `bool` | Whether data is current |
| `last_updated` | `Option<Instant>` | Last refresh time |
| `device_name` | `String` | Device friendly name |

## Storage
- Config persisted as JSON to `%APPDATA%\Audio Guardian Rust\config.json` via `Config::save()` / `Config::load()`.
- No database; no cloud sync; no local cache besides in-memory `AudioAutoMuteMonitor` state and `battery_history` Vec (max 100 points).

## API endpoints / service calls
- No HTTP server. Outbound:
  - GitHub Releases API `GET https://api.github.com/repos/farmanullah1/audio-auto-mute-rust/releases/latest` (via PowerShell `Invoke-RestMethod`, unauthenticated, rate-limited).
  - Windows toast via PowerShell `[Windows.UI.Notifications.ToastNotificationManager]` WinRT (no network).
- No REST/GraphQL/gRPC endpoints exposed.

## State management structure
- `Config` — shared `Arc<Mutex<Config>>`; read/write from GUI settings, headless loop, and callbacks.
- `AudioAutoMuteMonitor` — shared `Arc<Mutex<AudioAutoMuteMonitor>>`; holds all runtime state (tracked device, saved states, battery info, history).
- `SHUTDOWN: AtomicBool` — cross-thread shutdown signal for headless loop.
- `HOTKEY_PRESSED: AtomicBool` — hotkey debounce flag shared between polling thread and GUI/headless consumer.
- No Redux/Elm/flux; direct struct field mutation behind Mutex.

## Auth / permissions model
- No authentication.
- Runs as standard user; writes to `HKCU\...\Run` (start-on-boot) and `%APPDATA%` (config/log) — both user-writable, no elevation required.
- COM audio endpoint access may require audio endpoint access permissions (typically granted to interactive user).

# 7. How to Run / Build / Test / Deploy

## Prerequisites
- Windows 10 or 11
- Rust toolchain (stable) — install from https://rustup.rs/
- Git (optional, for cloning)

## Install steps
```bash
git clone https://github.com/farmanullah1/audio-auto-mute-rust.git
cd "audio-auto-mute-rust"
cargo build --release
```

## Dev server command
No dev server. Run directly:
```bash
cargo run               # headless mode
cargo run -- --gui      # GUI mode
cargo run -- --list-devices
cargo run -- --test-mute
cargo run -- --battery
```

## Build command
```bash
cargo build --release
```
Output: `target/release/audio-auto-mute-rust.exe`

## Test command
```bash
cargo test
```
4 unit tests in `src/config.rs` (time format validation, quiet-hours, config validation ranges).

## Deployment target / process
- GitHub tag (`v1.0.0`, `v2.0.0`) triggers the `release` job in `.github/workflows/ci.yml`.
- Release job builds `cargo build --release` on `windows-latest`, then uses `softprops/action-gh-release@v2` to attach `target/release/audio-auto-mute-rust.exe` to the GitHub release.
- Users download the EXE from the Releases page and run it directly (no installer, no code signing).
- CI `build` job was observed failing (see section 9) due to an incorrect `working-directory` path; fixed in commit after the failure but not re-verified.

# 8. Conventions & Code Style

## Naming conventions
- Files: snake_case (`callbacks.rs`, `session_mute.rs`, `audio_auto_mute_rust` crate name).
- Structs/types: PascalCase (`AudioAutoMuteMonitor`, `EarphoneBatteryInfo`, `DeviceProfile`, `SavedDeviceState`, `Config`).
- Functions/methods: snake_case (`mute_endpoint`, `refresh_battery`, `get_default_render_device`).
- COM interface method wrappers: PascalCase to match Windows API (`GetMute`, `SetMute`, `GetMasterVolumeLevelScalar`, `SetMasterVolumeLevelScalar`) — annotated with `#[allow(non_snake_case)]`.
- Constants: SCREAMING_SNAKE or CamelCase depending on origin (`DEVICE_STATE_ACTIVE`, `PKEY_BATTERY_PERCENT_FMTID`, `HOTKEY_PRESSED`).
- Windows API types used directly (`IMMDeviceEnumerator`, `IAudioEndpointVolume`, `PWSTR`, `GUID`).

## Folder organization rules
- `src/` — library + binary source.
- `src/audio/` — COM audio endpoints, mute logic, hotkey, session mute, callbacks (state machine).
- `src/battery/` — battery query (cfgmgr32) and monitor struct.
- `src/ui/` — eframe/egui views (app shell, status, settings, tray).
- Top-level: `main.rs` (binary entry), `lib.rs` (library root), `cli.rs`, `config.rs`, `logger.rs`, `notifications.rs`, `updater.rs`.
- `.github/workflows/ci.yml` — CI/CD.
- `assets/` — README SVG images.
- `target/` — build artifacts (gitignored).

## Import ordering
- `crate::` modules first, then external crates, then `std`, then `windows`.
- No enforced rustfmt/clippy configuration; style is informal.

## Commit / branch conventions
- Commit messages are free-form descriptive (e.g., "v2.0.0: Major feature release", "Fix CI workflow working directory").
- Single `master` branch; no visible PR/review process.
- Tags used for releases (`v1.0.0`, `v2.0.0`).

# 9. Known Issues, TODOs & Tech Debt

## Compiler warnings (non-blocking)
| Warning | File | Notes |
|---------|------|-------|
| `non_camel_case_types` for `CM_Get_Device_ID_List_SizeW` etc. | `src/battery/query.rs:12-18` | Windows API type aliases; could add `#[allow(non_camel_case_types)]` |
| `unused_mut` on `let mut app` | `src/main.rs:108` | `app` is never mutated after construction |
| `unused dependency` `tokio` | `Cargo.toml:13` | Declared but not used in code |
| `unused dependency` `uuid` | `Cargo.toml:48` | Declared but not used in code |
| `unused import` `PCWSTR` | `src/updater.rs` (historical; may be resolved) | — |

## Known bugs / rough edges
1. **Tray icon is non-functional**: `src/ui/tray.rs` creates a static blue icon with tooltip only; no menu, no show/hide window. `spawn_tray()` is declared but it is unclear whether it is called from `main.rs` (⚠️ UNCLEAR — verify call site).
2. **CI build failing**: `.github/workflows/ci.yml` previously referenced `working-directory: ./Audio Guardian Rust` which does not exist on the runner (repo root IS the project directory). Fixed in a commit after the observed failure; not yet re-verified on a green run.
3. **No code signing**: Executable is unsigned; Windows SmartScreen may block execution on first run.
4. **No installer**: Users download raw EXE; no uninstaller, no start-menu shortcut, no file associations.
5. **App-specific mute uses process-name exact matching**: May fail if process name differs from executable filename (e.g., `chrome.exe` vs actual image name).
6. **Low-battery warnings go to logger only**: No GUI toast or notification for low battery (inconsistent with disconnect notifications which do toast).
7. **Battery left/right/case classification is heuristic**: Relies on device name/ID containing "left"/"right"/"case"; misclassification possible.
8. **Auto-updater downloads unsigned EXE over HTTP/TLS but no signature verification**: Supply-chain risk.
9. **`AudioAutoMuteMonitor::new` clones `Config` into a separate `Arc` while `main.rs` also wraps `Config` in `Arc`**: Two separate `Config` instances can diverge; settings changes in GUI write to one `Arc`, but the monitor holds a reference to the other (⚠️ UNCLEAR — verify whether this causes config drift).
10. **`save()` called from `validate()` on every load if validation changed anything**: Could cause unexpected file writes on first launch.

## Incomplete features
- Per-device profiles exist in code/config but have no UI for creation/editing (must edit `config.json` directly).
- Tray menu / minimize-to-tray not implemented.
- Battery history X-axis is elapsed seconds, not wall-clock timestamps.
- No "About" window, no help screen, no device picker GUI (must use `--list-devices` and copy IDs manually).

## Performance concerns
- `GetAsyncKeyState` polled every 100ms in a dedicated thread (negligible CPU).
- Battery query via `cfgmgr32` runs synchronously on the monitor thread every `battery_check_interval_secs` (default 30s) — blocks the monitor thread during the query.
- `battery_history` Vec grows to 100 then `remove(0)` (O(n) shift) — negligible at 100 elements.

# 10. Open Areas for Improvement

## 🚀 New feature ideas
1. **Tray menu with show/hide window, mute toggle, quit** — `src/ui/tray.rs` currently only creates a static icon; add `tray-icon` menu items and wire window visibility.
2. **Minimize-to-tray** — intercept window close in `src/ui/app.rs` and hide instead of exit.
3. **Device picker in GUI** — replace manual `--list-devices` + config text input with a dropdown of detected endpoints.
4. **About / help screen** — version, license, build info, links to releases.
5. **Per-device profile UI** — add a table in Settings to create/edit/delete `DeviceProfile` entries (currently config-JSON only).
6. **Low-battery toast notification** — extend `check_low_battery_warnings` to also call `show_desktop_notification`.
7. **Bluetooth device-pairing helper** — surface a button to open Windows Bluetooth settings (`ms-settings:bluetooth`).
8. **Multiple earphone support** — track more than one device simultaneously (currently single `tracked_earphone_id`).
9. **Per-app volume profiles** — extend app-specific mute to remember per-process volume levels.
10. **Portable mode** — optional `--portable` flag to store config next to EXE instead of `%APPDATA%`.

## ✨ Existing-feature enhancements
11. **Fix config-drift risk** — ensure GUI settings writes and monitor reads share the same `Arc<Mutex<Config>>` instance.
12. **Add low-battery hysteresis in GUI** — show a visual warning banner in Status view when below threshold.
13. **Improve battery left/right/case detection** — add fallback heuristics or user override in Settings.
14. **Add log rotation / max file size** for `log_file` output.
15. **Add `--install` / `--uninstall` CLI flags** to manage the startup registry key from CLI.
16. **Add config import/export** button in Settings.
17. **Show "last muted/unmuted at" timestamp** in Status view.

## 🎨 UI polish opportunities
18. **Replace hardcoded blue square tray icon** with a proper earphone/headphone icon (`.ico` or embedded PNG).
19. **Add eframe `epaint` color theme customization** (accent color picker in Settings).
20. **Collapsible sections** in Settings (group by Audio, Battery, Notifications, System, Updater).
21. **Add `egui::CollapsingHeader` for advanced options** (quiet hours, profiles, app-specific mute).
22. **Improve status banner** — add an icon (🔊/🔇) next to text.
23. **Responsive width** for the battery graph (fill available panel width).
24. **Add tooltips** on every settings field (currently some have helper text, some do not).

## 🧭 UX flow improvements
25. **First-run wizard** — on first launch with no config, auto-detect earphones and prompt user to confirm tracking.
26. **Test-mute button feedback** — show a toast or in-app notification when test completes (currently console only).
27. **Auto-detect earphones on startup** without requiring manual config (already partially done in `discover_tracked_earphone`; surface result in UI).
28. **One-click "Mute Now" / "Unmute Now"** buttons in Status view.
29. **Show "Time since last disconnect"** in Status view.
30. **Add keyboard shortcuts** in GUI (e.g., Ctrl+M to toggle mute, Ctrl+, for settings).

## 🐛 Likely bug fixes
31. **Verify CI passes** after `working-directory` fix; add a release workflow smoke test.
32. **Verify `spawn_tray()` call site** in `main.rs`; if missing, add it or remove dead code.
33. **Check `Config` Arc sharing** between `main.rs` GUI branch and `AudioAutoMuteMonitor` to prevent settings drift.
34. **Handle `GetAsyncKeyState` on non-interactive sessions** (headless mode may not have a message queue; hotkey may not fire).
35. **Validate `--device-id` format** (GUID string) before storing in config.
36. **Handle `CoInitializeEx` failure** gracefully instead of `let _ =`.

## ⚡ Performance / code-quality wins
37. **Remove unused dependencies** `tokio` and `uuid` from `Cargo.toml` to reduce build time and binary size.
38. **Add `#[allow(non_snake_case)]` at module level** in `src/battery/query.rs` instead of per-type comments.
39. **Add `clippy` lints to CI** (`cargo clippy -- -D warnings`).
40. **Add `rustfmt` check to CI** (`cargo fmt --check`).
41. **Add integration tests** for `mute_endpoint` / `restore_endpoint` logic (currently only config unit tests).
42. **Replace `std::mem::transmute`** for COM function pointers in `src/battery/query.rs` with safer `std::mem::transmute_copy` or `unsafe extern "system"` bindings where possible.
43. **Cache `IAudioEndpointVolume` handles** instead of re-activating COM on every mute/restore call.

# 11. Quick-Reference Cheat Sheet

| If you want to change… | Look at… |
|------------------------|----------|
| Audio mute/restore logic | `src/audio/mute.rs` (`mute_endpoint`, `restore_endpoint`) |
| Auto-mute state machine (disconnect/reconnect) | `src/audio/callbacks.rs` (`process_state_transition`) |
| Bluetooth battery query | `src/battery/query.rs` (`query_bluetooth_battery`) |
| Battery struct / formatting | `src/battery/monitor.rs` (`EarphoneBatteryInfo`) |
| Config fields + defaults + validation | `src/config.rs` (`Config`, `DeviceProfile`, `Default`) |
| Config persistence (JSON path, save/load) | `src/config.rs` (`config_path`, `save`, `load`) |
| Start-on-boot registry | `src/config.rs` (`enable_start_on_boot`, `disable_start_on_boot`) |
| Quiet-hours time check | `src/config.rs` (`is_quiet_hours`) |
| Logging setup | `src/logger.rs` (`setup_logger`) |
| Desktop toast notifications | `src/notifications.rs` (`show_desktop_notification`) |
| Media pause key | `src/notifications.rs` (`trigger_media_pause`) |
| Auto-updater | `src/updater.rs` (`check_for_updates`, `download_and_apply_update`) |
| Global hotkey (Ctrl+Alt+M) | `src/audio/hotkey.rs` (`start_hotkey_polling`, `check_hotkey`) |
| App-specific process mute | `src/audio/session_mute.rs` (`mute_processes`) |
| GUI shell / theme / view switching | `src/ui/app.rs` (`AudioGuardianApp`, `View`) |
| Status dashboard + battery graph | `src/ui/status.rs` (`StatusView`) |
| Settings form | `src/ui/settings.rs` (`SettingsView`) |
| Tray icon | `src/ui/tray.rs` (`spawn_tray`) |
| CLI flags | `src/cli.rs` (`Cli`, `LogLevel`) |
| Binary entry / COM init / modes | `src/main.rs` (`main`, `run_gui`, `run_headless`) |
| Library root / module re-exports | `src/lib.rs` |
| CI workflow | `.github/workflows/ci.yml` |
| Dependencies / versions / features | `Cargo.toml` |

## How to Use This Document
Read sections 1–6 for project context (what the app does, how it's built, how data flows). Read section 7 to build and run locally. Read section 9 to understand known limitations before making changes. Then jump to section 10 to pick an improvement area — each idea lists the relevant file(s) so you can start implementing immediately. When editing, consult section 11 to locate the right file quickly, and follow the conventions in section 8.