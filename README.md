# Audio Guardian Rust

A lightweight Windows 10/11 audio-protection and Bluetooth-earphone companion utility built in Rust (`eframe`/`egui` + Windows Core Audio). Automatically mutes laptop speakers when wireless earphones disconnect, preserves manual user audio changes, monitors Bluetooth battery telemetry, and runs cleanly in the system tray or headless mode.

![Status Dashboard](assets/status-dashboard.svg)

![Settings View](assets/settings-view.svg)

![System Architecture](assets/architecture.svg)

## Features

| Category | Feature |
|---|---|
| **Safe Audio State Machine** | Ownership-tracked `IAudioEndpointVolume` mute/restore — only restores endpoints muted by Audio Guardian and never overwrites newer manual user mute/volume changes |
| **Disconnect Debounce** | Filters brief Bluetooth transport flaps before muting or notifying |
| **7-View Desktop UI** | Persistent sidebar navigation: **Dashboard**, **Devices**, **Automation**, **App Audio**, **History**, **Settings**, and **Help & Diagnostics** |
| **First-Run Setup Wizard** | Guided device discovery, protection mode selection, and safe setup when no device is configured |
| **Interactive System Tray** | Branded state-colored tray icon, live tooltip, **Open**, **Pause/Resume**, **Mute/Unmute**, **Rescan Devices**, **Settings**, **Quit**, plus configurable minimize/close-to-tray |
| **Single-Instance Guard** | Prevents duplicate monitor instances and brings the existing window to front on relaunch |
| **Manual Override & Pause** | Pause protection for 15 minutes, 1 hour, or indefinitely from the Dashboard, Automation view, or Tray |
| **Devices & Profiles** | Graphical playback endpoint picker, local device aliases, priority-ordered multi-device fallback, per-device profiles, and validated JSON import/export |
| **App-Specific Audio** | Live `IAudioSessionManager2` session viewer with one-click per-app mute rules and running/saved status |
| **Bluetooth Battery & Alerts** | Overall, left, right, and case battery/charging via `cfgmgr32` (never shows unknown as 0%), low-battery desktop notifications with hysteresis, and Dashboard warning banner |
| **History & Battery Chart** | Timestamped event log with category filters and gap-aware battery history graph (bounded retention) |
| **Diagnostics & Privacy** | Local-first design with zero telemetry; live capability diagnostics and **Sanitized Support Bundle** export (redacts user paths and device IDs) |
| **Backup & Log Rotation** | Full config JSON backup export, validated import preview with diff & automatic recovery copy, and automatic 5 MB log rotation |
| **Hardened Updater** | SemVer (including pre-release) comparison, trusted HTTPS GitHub host validation, SHA-256 checksum verification, and staged replacement with `.bak` rollback |

## Installation

### Download

- **v3.0.0 (Latest):** [Audio Guardian Rust v3.0.0 Releases](https://github.com/farmanullah1/audio-auto-mute-rust/releases/tag/v3.0.0)
  - **Windows Installer:** `AudioGuardianRust-Setup-v3.0.0.exe` (standard-user install, Start Menu shortcut, optional launch-at-login, uninstaller with option to keep or remove settings)
  - **Portable Executable:** `audio-auto-mute-rust.exe` (no installation required)
  - **Checksums:** `checksums.sha256`
- **Previous Releases (Preserved):**
  - [v2.0.0](https://github.com/farmanullah1/audio-auto-mute-rust/releases/tag/v2.0.0)
  - [v1.0.0](https://github.com/farmanullah1/audio-auto-mute-rust/releases/tag/v1.0.0)

> **Note:** Release binaries are currently unsigned (no Authenticode certificate). Always verify the SHA-256 hash against `checksums.sha256`:
> ```powershell
> Get-FileHash -Algorithm SHA256 .\audio-auto-mute-rust.exe
> ```

### Build from Source

```powershell
git clone https://github.com/farmanullah1/audio-auto-mute-rust.git
cd audio-auto-mute-rust
cargo build --release
```

The release binary will be at `target/release/audio-auto-mute-rust.exe`.

## Usage

### GUI Mode

```powershell
audio-auto-mute-rust.exe --gui
```

### Headless Mode (background)

```powershell
audio-auto-mute-rust.exe
```

### CLI Options

| Flag | Description |
|---|---|
| `--gui` | Launch GUI interface |
| `--list-devices` | List available audio playback endpoints |
| `--test-mute` | Test mute/unmute functionality on default device |
| `--battery` | Query Bluetooth battery status only |

## Configuration & Privacy

- Settings and recovery backups are stored locally under `%USERPROFILE%\.config\Audio Guardian Rust\config.json`.
- No accounts, analytics, or cloud sync are used. The only outbound network request is the optional GitHub Releases update check.
- Global hotkey: `Ctrl+Alt+M` toggles mute on the default playback device.

## Project Structure

```text
src/
  main.rs              - Entry point, single-instance guard, GUI worker & headless loop
  lib.rs               - Library root
  cli.rs               - CLI argument parsing (clap)
  config.rs            - Configuration, validation, multi-device migration, profiles, backup/restore
  diagnostics.rs       - System diagnostics & sanitized support bundle redaction
  logger.rs            - Tracing setup + 5 MB log rotation
  notifications.rs     - Windows toast notifications + media pause key
  updater.rs           - SemVer, HTTPS host validation, SHA-256 verification, staged rollback
  audio/
    devices.rs         - IMMDeviceEnumerator, IPropertyStore friendly names, IAudioEndpointVolume
    mute.rs            - Ownership-aware endpoint mute/restore
    hotkey.rs          - Global hotkey polling (Ctrl+Alt+M)
    session_mute.rs    - Per-app session enumeration & mute via IAudioSessionManager2
    callbacks.rs       - Core state machine, debounce, pause override, low-battery & charging rules
  battery/
    query.rs           - Bluetooth battery & charging query via cfgmgr32
    monitor.rs         - EarphoneBatteryInfo model
  ui/
    app.rs             - Main eframe app, tray command loop, minimize/close-to-tray
    sidebar.rs         - Persistent navigation rail
    theme.rs           - Shared design tokens & dark/light/system theme
    tray.rs            - Branded system tray icon & interactive menu
    views/
      dashboard.rs     - Protection banner, quick actions, battery, output, test controls
      devices.rs       - Graphical endpoint picker, aliases, profile CRUD & JSON import/export
      automation.rs    - Automation summary, pause override, quiet hours, battery & charging rules
      app_audio.rs     - Live audio sessions & per-app mute rules
      history.rs       - Timestamped event filters & gap-aware battery chart
      settings.rs      - General, audio, battery, tray/system, updater, backup & restore
      help_about.rs    - Privacy statement, live diagnostics, sanitized support bundle
      setup_wizard.rs  - Guided first-run setup wizard
installer/
  audio-guardian.iss   - Inno Setup 6 Windows installer script
```

## Troubleshooting

- **Battery shows unavailable:** Some Bluetooth headsets/earbuds do not expose battery properties through Windows `cfgmgr32`. Audio disconnect protection still works normally.
- **Verify endpoints / audio:** Run `audio-auto-mute-rust.exe --list-devices` or `--test-mute`.
- **Share diagnostics safely:** Use **Help & Diagnostics -> Copy Sanitized Support Bundle** to copy a report with user paths and device IDs redacted.

## License

MIT
