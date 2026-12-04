# Audio Guardian Rust

Windows application that automatically mutes your laptop speakers when your wireless earphones disconnect (low battery), and restores audio when they reconnect or start charging.

![Status Dashboard](assets/status-dashboard.svg)

![Settings View](assets/settings-view.svg)

![System Architecture](assets/architecture.svg)

## Features

| Category | Feature |
|----------|---------|
| **Audio Control** | Real `IAudioEndpointVolume` COM interface — actually mutes/unmutes system audio |
| **Notifications** | Windows toast notifications (WinRT) on disconnect/reconnect |
| **Logging** | File logging with `tracing_subscriber` (configurable log file path) |
| **Config Validation** | Auto-corrects invalid threshold/interval values on load |
| **Sleep/Wake** | Re-acquires COM enumerator after system sleep/wake |
| **GUI** | Modern eframe/egui interface with dark/light/system theme |
| **Status Dashboard** | Color-coded connection indicators, battery progress bars, protection armed/standby banner |
| **System Tray** | Tray icon with tooltip |
| **Start on Boot** | Windows registry auto-start (`HKCU\...\Run`) |
| **Quiet Hours** | Disable auto-mute during scheduled times (HH:MM format, overnight ranges supported) |
| **Global Hotkey** | `Ctrl+Alt+M` to manually toggle mute on default audio device |
| **Per-Device Profiles** | Different settings per earphone model (threshold, volume cap, mute/notify/pause) |
| **Charging Awareness** | Auto-unmutes audio when charging starts while in standby mode |
| **App-Specific Mute** | Mute specific processes (e.g. `chrome.exe`, `spotify.exe`) on disconnect, unmute on reconnect |
| **Battery History Graph** | Visual battery drain over time (last 100 samples) |
| **Auto-Updater** | Check GitHub releases for updates, download and install automatically |

## Installation

### Download

[Download v3.0.0 Installer](https://github.com/farmanullah1/audio-auto-mute-rust/releases/tag/v3.0.0)

[Download v2.0.0 (Legacy)](https://github.com/farmanullah1/audio-auto-mute-rust/releases/tag/v2.0.0)

Just download `audio-auto-mute-rust.exe` and run it. No installation required.

### Build from Source

```bash
git clone https://github.com/farmanullah1/audio-auto-mute-rust.git
cd audio-auto-mute-rust
cargo build --release
```

The release binary will be at `target/release/audio-auto-mute-rust.exe`.

## Usage

### GUI Mode

```bash
audio-auto-mute-rust.exe --gui
```

### Headless Mode (background)

```bash
audio-auto-mute-rust.exe
```

### CLI Options

| Flag | Description |
|------|-------------|
| `--gui` | Launch GUI interface |
| `--list-devices` | List available audio playback endpoints |
| `--test-mute` | Test mute/unmute functionality on default device |
| `--battery` | Query Bluetooth battery status only |

## Configuration

Settings are persisted to `%APPDATA%\Audio Guardian Rust\config.json`. The GUI Settings view lets you configure:

- **Earphone Device Name/ID**: Identify your wireless earphones
- **Low Battery Threshold**: Percentage at which warnings trigger (0-100)
- **Battery Monitoring**: Enable/disable continuous battery polling
- **Check Interval**: How often to check battery (1-3600 seconds)
- **Mute New Default Only**: Mute only the new default output on disconnect
- **Mute All Non-Earphone Outputs**: Mute all active endpoints except earphones
- **Restore on Reconnect**: Restore previous mute state when earphones reconnect
- **Pause Media**: Send Play/Pause media key on disconnect
- **Desktop Notifications**: Show Windows toast notifications
- **Safe Volume Cap**: Cap speaker volume when muting (0 = disabled)
- **Start on Windows Boot**: Auto-launch at login
- **Quiet Hours**: Disable auto-mute during scheduled times
- **App-Specific Mute**: Comma-separated process names to mute on disconnect
- **Log Level**: DEBUG/INFO/WARNING/ERROR verbosity
- **Theme**: System/Light/Dark

## Project Structure

```
src/
  main.rs          - Entry point (GUI/headless selection)
  lib.rs           - Library root
  cli.rs           - CLI argument parsing (clap)
  config.rs        - Configuration management + validation
  logger.rs        - Logging setup (console + file)
  updater.rs       - GitHub releases auto-updater
  audio/           - Audio endpoint control
    devices.rs     - IMMDeviceEnumerator, IAudioEndpointVolume COM
    mute.rs        - Mute/unmute endpoints
    hotkey.rs      - Global hotkey polling (Ctrl+Alt+M)
    session_mute.rs - App-specific mute via IAudioSessionManager2
    callbacks.rs   - Core auto-mute state machine logic
  battery/         - Battery monitoring
    query.rs       - Bluetooth battery query via cfgmgr32
    monitor.rs     - EarphoneBatteryInfo struct
  notifications.rs - Desktop notifications + media pause
  ui/              - GUI components (eframe/egui)
    app.rs         - Main app, theme, hotkey check
    status.rs      - Status view with battery graph
    settings.rs    - Settings view
    tray.rs        - System tray icon
    mod.rs         - UI module exports
```

## Development

```bash
# Run tests
cargo test

# Check for compilation errors
cargo check

# Build release
cargo build --release

# Run in GUI mode
cargo run -- --gui
```

## License

MIT

## Releases

- [v3.0.0 (Latest)](https://github.com/farmanullah1/audio-auto-mute-rust/releases/tag/v3.0.0)
- [v2.0.0 (Legacy)](https://github.com/farmanullah1/audio-auto-mute-rust/releases/tag/v2.0.0)
- [v1.0.0 (Legacy)](https://github.com/farmanullah1/audio-auto-mute-rust/releases/tag/v1.0.0)
