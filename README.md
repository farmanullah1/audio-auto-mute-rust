# Audio Guardian Rust

Windows application that automatically mutes your laptop speakers when your wireless earphones disconnect (low battery), and restores audio when they reconnect or start charging.

## Features

- **Auto-mute on disconnect**: Automatically mutes audio endpoints when earphones disconnect
- **Battery monitoring**: Monitors Bluetooth earphone battery levels and warns when low
- **Auto-unmute on reconnect**: Restores previous audio state when earphones reconnect
- **GUI**: Modern eframe/egui interface with system tray integration
- **CLI**: Headless mode for background operation
- **Notifications**: Desktop toast notifications and media pause on disconnect
- **Configuration**: Persistent settings with safe volume caps

## Installation

Download the latest installer from the [Releases](https://github.com/farmanullah1/audio-auto-mute-rust/releases) page.

## Build from Source

```bash
git clone https://github.com/farmanullah1/audio-auto-mute-rust.git
cd audio-auto-mute-rust
cargo build --release
```

## Usage

### GUI Mode
```bash
audio-auto-mute-rust.exe --gui
```

### Headless Mode
```bash
audio-auto-mute-rust.exe
```

### CLI Options
```
--gui           Launch GUI interface
--list-devices  List available audio devices
--test-mute     Test mute functionality
--battery       Query battery status only
```

## Project Structure

```
src/
  main.rs          - Entry point (GUI/headless)
  lib.rs           - Library root
  config.rs        - Configuration management
  logger.rs        - Logging setup
  audio/           - Audio endpoint control
  battery/         - Battery monitoring
  cli.rs           - CLI argument parsing
  notifications.rs - Desktop notifications
  ui/              - GUI components (eframe/egui)
```

## License

MIT
