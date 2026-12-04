# Changelog

All notable changes to **Audio Guardian Rust** are documented in this file.

## [3.0.0] - 2026-12-04

### Added
- **Guided First-Run Setup Wizard** for selecting earphones, protection mode, and safe onboarding.
- **7-View Navigation Shell** with persistent sidebar: Dashboard, Devices, Automation, App Audio, History, Settings, and Help & Diagnostics.
- **Interactive System Tray** with branded state-colored icon, dynamic tooltip, Open/Pause/Mute/Rescan/Settings/Quit actions, minimize/close-to-tray, and Windows single-instance guard.
- **Manual Override & Pause Controls** (15 min, 1 hour, indefinite, and resume) respected by the automatic state machine.
- **Graphical Devices & Profiles Manager** with Windows endpoint discovery (`PKEY_Device_FriendlyName`), local aliases, priority-ordered multi-device fallback, profile CRUD, and validated profile JSON import/export.
- **App Audio Manager** with live `IAudioSessionManager2` session viewer and one-click per-app mute rules.
- **Timestamped Event History & Gap-Aware Battery Chart** with category filters and bounded retention.
- **Diagnostics & Sanitized Support Bundle** redacting user paths and Windows device IDs, plus **Config Backup/Import Preview/Restore** and **5 MB Log Rotation**.
- **Hardened Updater & Windows Installer** with SemVer pre-release ordering, trusted GitHub HTTPS host validation, SHA-256 checksum verification, staged `.bak` rollback, and Inno Setup installer (`installer/audio-guardian.iss`).

### Fixed
- Single authoritative live configuration shared between GUI and monitor worker.
- Ownership-aware audio restoration that never overwrites newer manual user mute/volume changes.
- Charging awareness now respects `auto_unmute_on_charging`, pause/quiet hours, and `saved_device_states` instead of forcing volume to 50%.
- Unknown battery values are omitted from history instead of recorded as `0%`.
- Low-battery warnings now trigger Windows desktop notifications and Dashboard alerts with 5% hysteresis.

## [2.0.0] - 2026-12-03

### Added
- Initial Rust GUI (`eframe`/`egui`), battery history graph, quiet hours, global hotkey (`Ctrl+Alt+M`), per-device profiles, app-specific mute, and GitHub release checker.

## [1.0.0] - 2026-12-02

### Added
- Initial Windows Core Audio (`IAudioEndpointVolume`) auto-mute on Bluetooth earphone disconnect and `cfgmgr32` battery monitoring.
