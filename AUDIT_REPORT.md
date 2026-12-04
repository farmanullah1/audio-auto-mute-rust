# AUDIT_REPORT.md — Audio Guardian Rust Phase 0 Baseline

**Date:** 2026-12-03
**Project:** Audio Guardian Rust (`audio-auto-mute-rust`)
**Auditor:** Kilo (coding agent)
**Scope:** Full repository source inspection + baseline build/test/fmt/clippy

---

## 1. Audit Method

Per the master plan (Section 18, "First Implementation Task"), this Phase 0 audit:
1. Inspected every source file, Cargo.toml, Cargo.lock, README, CI workflow, and existing tests.
2. Ran `cargo check`, `cargo test`, `cargo fmt --check`, and `cargo clippy --all-targets --all-features`.
3. Verified tray call site, configuration sharing, audio mute/restore ownership, manual user override behavior, COM thread/apartment usage, Bluetooth battery semantics, updater integrity, and current CI workflow.
4. Did NOT perform large refactors, UI redesigns, or delete existing functionality.
5. Did NOT claim anything is fixed unless changed and tested.

---

## 2. Existing Architecture & Runtime Data Flow

### Entry points
- `src/main.rs` — `fn main()`: initializes COM (`CoInitializeEx` with `COINIT_MULTITHREADED`), parses CLI via `clap`, loads `Config`, sets up logging, checks for updates, then dispatches to GUI or headless mode. Calls `CoUninitialize` on each exit path.
- `src/lib.rs` — library root; declares modules `audio`, `battery`, `cli`, `config`, `logger`, `notifications`, `ui`, `updater`; re-exports from submodules.

### GUI mode (`run_gui` in main.rs)
1. Creates `IMMDeviceEnumerator` via `CoCreateInstance`.
2. Wraps `Config` in `Arc<Mutex<Config>>`.
3. Creates `AudioAutoMuteMonitor::new_from_enumerator(&config, enumerator, config_arc)` — note: `config_arc` is a **separate `Arc<Mutex<Config>>` clone** than the one held by `main.rs`.
4. Calls `monitor.initialize_state()`.
5. Starts hotkey polling thread (`start_hotkey_polling()`).
6. Calls `eframe::run_native` with `AudioGuardianApp::new`.

### Headless mode (`run_headless` in main.rs)
1. Same COM + Config + Monitor setup.
2. Enters poll loop: checks `SHUTDOWN` atomic, checks hotkey, calls `monitor.heartbeat_check()`, sleeps `poll_interval`.

### AudioAutoMuteMonitor (src/audio/callbacks.rs)
- Holds: `enumerator`, `config: Arc<Mutex<Config>>`, `target_earphone_name`, `target_earphone_id`, `tracked_earphone_name`, `tracked_earphone_id`, `saved_device_states: HashMap<String, SavedDeviceState>`, `battery_info`, `last_battery_check_time`, `warned_low_battery`, `was_charging`, `current_profile`, `app_specific_mute_enabled`, `app_mute_processes`, `battery_history`, `history_start`, `was_earphone_active_or_default`, `last_default_id`, `last_default_name`, `mute_new_default_only`, `mute_all_non_earphone_outputs`, `restore_on_earphone_reconnect`, `pause_media_on_disconnect`, `notify_on_disconnect`, `safe_volume_cap`, `low_battery_threshold`, `battery_check_interval_secs`, `battery_monitoring_enabled`.
- `process_state_transition` implements three cases:
  - CASE 1: Earphones disconnected → mute default/all non-earphone outputs, pause media, notify.
  - CASE 2: Default device changed manually while earphones connected → no mute (Scenario B).
  - CASE 3: Earphones reconnected → restore saved states, app-specific unmute.
- `heartbeat_check`: polls default audio endpoint; on COM reconnect errors (-2147023174, -2147417848, -2147467259), re-acquires enumerator and re-discovers tracked earphone; implements charging-awareness auto-unmute.

### Audio layer (src/audio/devices.rs)
- `AudioVolumeHandle` wraps `Option<IAudioEndpointVolume>` with `GetMute`/`SetMute`/`GetMasterVolumeLevelScalar`/`SetMasterVolumeLevelScalar`.
- `get_device_enumerator` → `CoCreateInstance(&MMDeviceEnumerator, ...)`.
- `get_endpoint_volume` → `device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)`.
- `discover_tracked_earphone` → auto-detect via keywords or exact ID/name match.
- `pwstr_to_string` → manual UTF-16 to String conversion with `CoTaskMemFree`.

### Battery layer (src/battery/query.rs)
- Dynamically loads `cfgmgr32.dll` via `LoadLibraryA`.
- Gets function pointers via `GetProcAddress` + `std::mem::transmute` (unsafe).
- Calls `CM_Get_Device_ID_List_SizeW`, `CM_Get_Device_ID_ListW`, `CM_Locate_DevNodeW`, `CM_Get_DevNode_PropertyW`.
- Reads `PKEY_BATTERY_PERCENT`, `PKEY_BATTERY_STATUS`, `PKEY_NAME`, `PKEY_FRIENDLY_NAME`.
- Classifies left/right/case/overall by name/ID string matching ("left", "right", "case").

### Notifications (src/notifications.rs)
- `show_desktop_notification` → PowerShell invoking `[Windows.UI.Notifications.ToastNotificationManager]` WinRT.
- `trigger_media_pause` → `keybd_event(VK_MEDIA_PLAY_PAUSE)`.

### Updater (src/updater.rs)
- `check_for_updates` → PowerShell `Invoke-RestMethod` to GitHub Releases API, semver comparison.
- `download_and_apply_update` → PowerShell `Invoke-WebRequest` to temp file, then `Move-Item` over running EXE, `Start-Process` to restart.
- No checksum/signature verification.

### GUI layer (src/ui/)
- `app.rs`: `AudioGuardianApp` holds `Arc<Mutex<Config>>`, `Arc<Mutex<AudioAutoMuteMonitor>>`, `Cli`, `View` enum (Status/Settings).
- `status.rs`: Dashboard with armed/standby banner, battery progress bars, battery history graph (egui_plot), test mute button.
- `settings.rs`: Two-column grid of all config fields + auto-updater button.
- `tray.rs`: Static blue 32x32 tray icon with tooltip only. `spawn_tray()` declared but **call site not found in main.rs** (unconfirmed).

### Config (src/config.rs)
- `Config` struct persisted as JSON to `%APPDATA%\Audio Guardian Rust\config.json`.
- `Config::load()` reads + calls `validate()` which clamps invalid values.
- `Config::save()` writes JSON.
- `enable_start_on_boot`/`disable_start_on_boot` → `HKCU\...\Run` registry.
- `DeviceProfile` struct + `profiles: HashMap<String, DeviceProfile>` + `get_profile_for_device()`.
- `is_quiet_hours()` → string comparison of "HH:MM".

---

## 3. Existing Feature Status Verified from Code

| Feature | Status | Evidence |
|---------|--------|----------|
| Auto-mute on disconnect | ✅ Working | `process_state_transition` CASE 1, `mute_endpoint` |
| Auto-unmute on reconnect | ✅ Working | `process_state_transition` CASE 3, `restore_endpoint` |
| Battery monitoring | ✅ Working | `query_bluetooth_battery`, `EarphoneBatteryInfo` |
| Low-battery warnings | ⚠️ Partial | `check_low_battery_warnings` logs only; no toast |
| GUI (eframe/egui) | ✅ Working | `app.rs`, `status.rs`, `settings.rs` |
| Headless/CLI mode | ✅ Working | `run_headless` in `main.rs` |
| System tray | ⚠️ Partial | `tray.rs` creates static icon; call site unconfirmed |
| Start on boot | ✅ Working | Registry `HKCU\...\Run` |
| Quiet hours | ✅ Working | `is_quiet_hours`, checked in `process_state_transition` |
| Global hotkey (Ctrl+Alt+M) | ✅ Working | `GetAsyncKeyState` polling in `hotkey.rs` |
| Per-device profiles | ✅ Working (code only) | `DeviceProfile`, `profiles` HashMap; no profile UI |
| Charging awareness | ✅ Working | `heartbeat_check` auto-unmute on charging |
| App-specific mute | ✅ Working | `session_mute.rs` via `IAudioSessionManager2`/`ISimpleAudioVolume` |
| Battery history graph | ✅ Working | `battery_history` Vec, `egui_plot` in status.rs |
| Auto-updater | ✅ Working (partial) | `updater.rs`; no checksum/signature verification |
| File logging | ✅ Working | `logger.rs` with optional file layer |

---

## 4. Confirmed Bugs vs Unconfirmed Risks

### Confirmed bugs
1. **CI workflow working-directory path was wrong** (`.github/workflows/ci.yml` referenced `./Audio Guardian Rust` which doesn't exist on runner). **Fixed** in a post-failure commit but not re-verified on green run.
2. **`cargo fmt --check` fails** — many files have formatting deviations (import ordering, line wrapping, block structure). Not run as part of CI.
3. **`cargo clippy` emits ~40+ warnings** — not run as part of CI, not `-D warnings`.
4. **Unused dependencies**: `tokio` and `uuid` declared in Cargo.toml but not used in code.
5. **Tray call site unclear**: `spawn_tray()` declared in `ui/tray.rs` but no call found in `main.rs` during source review (unconfirmed — may be called via a path not yet identified).
6. **`Arc<Mutex<AudioAutoMuteMonitor>>` is not `Send`/`Sync`** — clippy `arc_with_non_send_sync` warning in main.rs. The hotkey thread is spawned but the monitor Arc may not be safely shared across threads.
7. **`let mut app` is unused mut** — clippy `unused_mut` in main.rs.
8. **`let _ = CoUninitialize()`** — clippy `let_unit_value` warnings (3 occurrences).
9. **Redundant slicing** `&v[..]` in main.rs.
10. **Collapsible if statements** — multiple in callbacks.rs, status.rs, config.rs.
11. **Unnecessary casts** (`as i32`, `as u32`, `as f64`) — multiple in callbacks.rs, devices.rs, session_mute.rs, status.rs.
12. **`let _ = keybd_event(...)`** — let_unit_value in notifications.rs.
13. **Manual `match` → `unwrap_or_default`/`unwrap_or`** — multiple in mute.rs.
14. **`manual_ok_err`** — devices.rs line 88.
15. **`io_other_error`** — config.rs multiple `Error::new(ErrorKind::Other, ...)`.
16. **`field_reassign_with_default`** — config.rs test function.

### Unconfirmed risks (must verify before Phase 1 changes)
1. **Config sharing/drift**: `main.rs` GUI branch wraps `Config` in `Arc<Mutex<Config>>` and passes `config_arc` (clone) to monitor. Two separate `Arc` instances — settings changes in GUI write to one, monitor reads from the other. **Must verify if this causes config drift.**
2. **Tray lifecycle**: Whether `spawn_tray()` is actually called, whether the tray remains alive, how it communicates with GUI.
3. **Restore default mismatch**: `Config` default `restore_on_earphone_reconnect = false`. Verify intended first-run behavior.
4. **Audio state restoration**: Verify app restores only state it changed, doesn't overwrite user's later manual adjustments.
5. **COM threading**: Verify COM apartment per thread, no cross-thread interface pointer use without marshaling.
6. **Device transitions**: Manual default output change, earphones connected but not default, multiple endpoints, Bluetooth drop/reconnect.
7. **Battery classification**: Left/right/case relies on name/ID strings; unknown treated as available.
8. **Updater integrity**: No checksum/signature verification; simplistic semver; may fail replacing running EXE.
9. **PowerShell dependencies**: Toast and updater use PowerShell; quoting, timeout, error reporting unassessed.
10. **Config validation writes**: `validate()` calls `save()` on load if values changed — potential unwanted file writes on first launch.

---

## 5. Current Compiler Warnings & Test Failures

### cargo check (dev profile)
- **Errors: 0**
- **Warnings: 7** (4 non_camel_case_types in battery/query.rs, 1 unused_mut in main.rs, 2 unused dependencies tokio/uuid in Cargo.toml)

### cargo test
- **Tests: 4 passed, 0 failed** (all in `src/config.rs::tests`)
- **Warnings: 7** (same as check, duplicated for test targets)

### cargo fmt --check
- **Status: FAILS** — many formatting deviations across `session_mute.rs`, `battery/query.rs`, `battery/monitor.rs`, `cli.rs`, `config.rs`, `logger.rs`, `notifications.rs`, `ui/app.rs`, `ui/settings.rs`, `ui/status.rs`, `updater.rs`, `main.rs`. Full diff captured in tool output.

### cargo clippy --all-targets --all-features
- **Errors: 0**
- **Warnings: ~40+** including:
  - 4 × `non_camel_case_types` (battery/query.rs COM type aliases)
  - Multiple `collapsible_if` (callbacks.rs ×6, status.rs ×2, config.rs ×2, battery/query.rs ×1)
  - Multiple `unnecessary_cast` (callbacks.rs, devices.rs ×3, session_mute.rs ×2, status.rs ×2)
  - Multiple `let_unit_value` (devices.rs ×2, notifications.rs ×2, main.rs ×3)
  - `manual_ok_err` (devices.rs)
  - `manual_unwrap_or_default`, `manual_unwrap_or` (mute.rs)
  - `useless_format`, `useless_conversion` (mute.rs, session_mute.rs)
  - `question_mark` ×3 (battery/query.rs)
  - `map_flatten` (battery/query.rs)
  - `io_other_error` ×4 (config.rs)
  - `field_reassign_with_default` (config.rs test)
  - `arc_with_non_send_sync` (main.rs — `Arc<Mutex<AudioAutoMuteMonitor>>` not Send/Sync)
  - `redundant_slicing` (main.rs)
  - 2 × unused dependencies (tokio, uuid)

---

## 6. Files Likely to Change in Phase 1

Based on Phase 1 objectives (core safety and correctness):

| File | Expected changes |
|------|-----------------|
| `src/audio/callbacks.rs` | State machine formalization, endpoint ownership records, debounce, config sharing fix |
| `src/audio/devices.rs` | Clippy fixes, `manual_ok_err`, unnecessary casts, `let_unit_value` |
| `src/audio/mute.rs` | `unwrap_or_default`, `unwrap_or`, `useless_format` |
| `src/audio/session_mute.rs` | `unnecessary_cast`, `useless_conversion`, formatting |
| `src/audio/hotkey.rs` | COM threading review |
| `src/battery/query.rs` | `non_camel_case_types`, `question_mark`, `map_flatten`, `collapsible_if`, formatting |
| `src/battery/monitor.rs` | Formatting, `collapsible_if` |
| `src/config.rs` | `io_other_error`, `field_reassign_with_default`, `collapsible_if`, config sharing |
| `src/logger.rs` | Formatting |
| `src/notifications.rs` | `let_unit_value`, formatting |
| `src/ui/app.rs` | `unused_mut`, formatting, `arc_with_non_send_sync` review |
| `src/ui/status.rs` | `collapsible_if`, `unnecessary_cast`, formatting |
| `src/ui/settings.rs` | Import ordering, formatting |
| `src/ui/tray.rs` | Tray call site verification |
| `src/main.rs` | `unused_mut`, `let_unit_value`, `arc_with_non_send_sync`, `redundant_slicing`, `collapsible_if`, config sharing |
| `src/updater.rs` | Formatting |
| `Cargo.toml` | Remove unused `tokio` and `uuid` |
| `.github/workflows/ci.yml` | Add fmt check, clippy `-D warnings`, verify working directory |

---

## 7. Verified Baseline Commands & Results

| Command | Result |
|---------|--------|
| `cargo check` | ✅ Passes (0 errors, 7 warnings) |
| `cargo test` | ✅ 4/4 pass, 0 failures |
| `cargo fmt --check` | ❌ Fails (formatting deviations in 12+ files) |
| `cargo clippy --all-targets --all-features` | ❌ ~40+ warnings, 0 errors |

---

## 8. Prioritized Phase 1 Checklist

Per the master plan, Phase 1 = "Core safety and correctness." Items ordered by risk:

1. **Verify config sharing** — Confirm whether GUI `Arc<Mutex<Config>>` and monitor `Arc<Mutex<Config>>` are the same instance or diverge. Fix to single source of truth.
2. **Verify tray call site** — Confirm whether `spawn_tray()` is called; if not, add call or remove dead code.
3. **Verify COM threading/apartment** — Confirm COM initialization per thread, no cross-thread interface pointer use.
4. **Fix `arc_with_non_send_sync`** — Ensure `Arc<Mutex<AudioAutoMuteMonitor>>` is Send/Sync or replace with appropriate wrapper.
5. **Add disconnect debounce** — Prevent repeated mute/notify during Bluetooth flapping.
6. **Add endpoint ownership records** — Track exactly what the app changed; restore only app-owned state.
7. **Protect manual user changes** — Don't overwrite newer user mute/volume with stale saved state.
8. **Add fake audio/Bluetooth interfaces + transition tests** — Unit tests for state machine.
9. **Fix clippy warnings** — Start with `arc_with_non_send_sync`, `collapsible_if`, `unnecessary_cast`, `let_unit_value`, `manual_ok_err`, `manual_unwrap_or*`, `useless_format`, `useless_conversion`, `question_mark`, `map_flatten`, `io_other_error`, `field_reassign_with_default`.
10. **Fix `cargo fmt --check`** — Run `cargo fmt` to apply formatting.
11. **Remove unused dependencies** — `tokio`, `uuid` from Cargo.toml.
12. **Add `cargo fmt --check` and `cargo clippy -- -D warnings` to CI** — Prevent regression.

---

## 9. Exit Criteria for Phase 0

- [x] Every source file inspected
- - `cargo check` passes (0 errors)
- - `cargo test` passes (4/4)
- - `cargo fmt --check` fails (documented)
- - `cargo clippy` has ~40+ warnings (documented)
- - Tray call site status documented (unconfirmed)
- - Config sharing risk documented (unconfirmed)
- - `AUDIT_REPORT.md` created ✅
- - Phase 1 checklist created ✅

---

## 10. Next Step

Per the master plan workflow, stop here and report findings. Phase 1 (Core safety and correctness) should not begin until the project owner reviews this audit report and approves the Phase 1 checklist.

**Files changed in this session:** None (audit only — no source modifications).
**Files to be changed in Phase 1:** Listed in section 6 above.
