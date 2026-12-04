# Audio Guardian Rust — Complete Improvement Plan & Master Implementation Prompt

**Project:** Audio Guardian Rust (`audio-auto-mute-rust`)  
**Platform:** Windows 10 and Windows 11  
**Language / GUI:** Rust 2024, `eframe` / `egui` 0.31  
**Document purpose:** A practical product, UX, engineering, reliability, security, testing, and release plan for improving the existing application without losing its working functionality.

---

## 1. Executive Summary

Audio Guardian Rust is a Windows desktop utility that monitors Bluetooth earphones and protects users from sound unexpectedly switching to laptop speakers when their earphones disconnect. Depending on configuration, it mutes the default playback endpoint or other selected outputs, optionally pauses media, sends notifications, and restores saved audio state when the earphones reconnect.

The project already has a meaningful foundation: a Rust implementation, Windows Core Audio integration, Bluetooth battery queries through Windows device-property APIs, a GUI and headless mode, JSON configuration, quiet hours, a global hotkey, per-device profile data structures, app-specific mute, battery history, startup registration, logging, and a GitHub-release updater.

The next release should not simply add many settings. It should make the core protection behavior **predictable, safe, transparent, easy to configure, and genuinely dependable**, then make the desktop experience feel like a polished Windows product.

### Product direction

Build Audio Guardian Rust into a polished, lightweight Windows audio-protection and Bluetooth-earphone companion utility with:

1. A clear live dashboard that explains what the application is doing and why.
2. Guided first-run setup and reliable earphone/device selection.
3. A safe, testable audio state machine that never unexpectedly overwrites user audio choices.
4. An interactive system tray and proper background behavior.
5. Understandable automation, battery alerts, quiet hours, and per-device rules.
6. Helpful diagnostics, history, recovery controls, and clear error messages.
7. Secure updates, repeatable builds, tests, installer/uninstaller support, and documentation.

### Main rule

**Improve the existing application; do not replace it with a new project or rewrite working Windows audio logic without evidence that a change is required.** Preserve the current Rust/egui architecture unless the repository audit proves a focused change is necessary.

---

## 2. Source-Based Understanding of the Existing App

This section reflects the supplied `agent.md` project document. It is a project overview, not a fresh source-code audit. Every item marked unclear or risky must be verified against the actual repository before implementation.

### 2.1 What the app currently does

- Detects a configured or discovered Bluetooth earphone device.
- Monitors Bluetooth battery information using Windows device properties through `cfgmgr32`.
- Detects earphone connection-state transitions through the current monitor/polling architecture.
- Mutes the default playback endpoint after a qualifying earphone disconnect.
- Can optionally mute non-earphone outputs, pause media, and show a desktop toast.
- Can restore saved endpoint mute/volume state when the earphones reconnect, subject to configuration.
- Can show overall, left, right, and case battery values when Windows exposes usable properties.
- Has low-battery threshold configuration, although the current warning path is described as logger-only.
- Supports GUI mode and headless/CLI mode.
- Includes quiet hours, start-on-boot, a `Ctrl+Alt+M` mute toggle, app-specific process mute, battery history, per-device profile data, file logging, and a GitHub Releases update flow.

### 2.2 Existing implementation and architecture

| Area | Current implementation described in `agent.md` |
|---|---|
| Language | Rust 2024 edition |
| GUI | `eframe` / `egui` 0.31 |
| Battery graph | `egui_plot` 0.31 |
| Windows integration | `windows` crate 0.59, Windows Core Audio COM APIs, `cfgmgr32`, registry, ToolHelp and input APIs |
| Configuration | `serde` / `serde_json`, stored under `%APPDATA%\Audio Guardian Rust\config.json` |
| Logging | `tracing` / `tracing-subscriber` |
| CLI | `clap` 4 |
| Tray | `tray-icon` 0.11; current implementation is described as incomplete/static |
| Update | GitHub Releases API, currently invoked through PowerShell |
| Runtime state | Shared structs using `Arc<Mutex<...>>`, plus atomics for shutdown/hotkey state |
| Audio logic | `src/audio/callbacks.rs`, `devices.rs`, `mute.rs`, `session_mute.rs`, `hotkey.rs` |
| Battery logic | `src/battery/query.rs`, `monitor.rs` |
| GUI | `src/ui/app.rs`, `status.rs`, `settings.rs`, `tray.rs` |

### 2.3 Existing features to preserve

Do not remove or silently regress these capabilities while improving the app:

- Automatic mute after a qualifying earphone disconnect.
- Saved-state-aware audio restoration on reconnect.
- Bluetooth battery monitoring and battery-history graph.
- Low-battery threshold configuration.
- Optional media pause and desktop notifications.
- Quiet-hours scheduling, including overnight ranges.
- Global mute hotkey (`Ctrl+Alt+M`) unless replaced by a demonstrably more reliable implementation with a migration path.
- App-specific mute.
- Per-device profile data and configuration support.
- Charging-related behavior where the source code confirms the intended meaning and conditions.
- Start on Windows login.
- GUI and headless/CLI operation.
- JSON configuration compatibility.
- Logging and GitHub update capability, upgraded safely rather than removed.

### 2.4 Current GUI limitations described in the source document

- Only Status and Settings views are documented.
- Settings are presented in a dense two-column grid.
- Navigation is mainly bottom buttons rather than a persistent navigation structure.
- No guided first-run setup.
- No proper graphical device picker.
- No dedicated device-management/profile screen.
- No dedicated history, diagnostics, help, or About screen.
- Tray implementation is static or incomplete, and its call site is unclear.
- No proper minimize-to-tray workflow is documented.
- No meaningful UI transitions or shared design system are documented.
- Current status uses red/green banners and basic battery bars/graph.
- Fixed initial window dimensions are documented; resizing behavior needs review.
- Some status is communicated through color and may not be accessible to all users.

### 2.5 Important known issues and uncertain claims

The coding agent must verify these before changing behavior:

1. **Shared configuration consistency:** `AudioAutoMuteMonitor::new` reportedly clones `Config` into a separate `Arc`, while the GUI also owns a config `Arc`. Establish whether settings edits reach the monitor. There must be one authoritative live configuration source.
2. **Tray startup and lifecycle:** `spawn_tray()` is declared, but the documented call site is unclear. Verify whether the tray actually starts, whether it remains alive, and how it communicates with the GUI.
3. **Restore default mismatch:** The feature description says restore-on-reconnect works, but the documented `Config` default is `restore_on_earphone_reconnect = false`. Verify the actual default and intended first-run behavior. Do not change it silently.
4. **Audio state restoration:** Verify that the app restores only state it changed and does not overwrite a user's later manual mute or volume adjustment.
5. **COM threading and lifetime:** Verify COM initialization per thread/apartment and ensure COM interface pointers are not used across incompatible threads.
6. **Device transitions:** Verify behavior when the default output changes manually, the earphones connect but are not the default output, multiple playback endpoints exist, or Bluetooth briefly drops and reconnects.
7. **Battery classification:** Left/right/case classification currently relies on names/IDs. Treat unknown battery data as unknown, not as 0%. Provide a user override rather than presenting heuristic identification as certainty.
8. **Low-battery alerts:** The documented logic logs warnings but does not consistently present a desktop toast or dashboard alert.
9. **Charging semantics:** Verify exactly which Bluetooth battery property indicates charging. Do not confuse earbud/case charging with laptop AC power. Label each source clearly.
10. **Updater integrity:** The current updater has no documented checksum or signature verification, has simplistic version comparison, and may fail when replacing a running executable.
11. **PowerShell dependencies:** Toast and updater paths use PowerShell. Assess quoting, process startup, timeout, error reporting, and whether a native Rust implementation is justified.
12. **CI:** A workflow path issue was reportedly fixed but not re-verified. Confirm the current workflow is green on a clean checkout.
13. **Config validation and writes:** Verify whether validation writes configuration during load and whether it can cause unwanted changes or repeated writes.
14. **App-specific mute:** Verify executable matching, per-session handling, and whether all relevant sessions are restored independently.
15. **Dependency cleanup:** `tokio` and `uuid` are documented as possibly unused. Confirm with source search and Cargo tooling before removing them.

---

## 3. Goals, Non-Goals, and Product Principles

### 3.1 Goals

- Make disconnect protection reliable and understandable.
- Make setup simple for a non-technical Windows user.
- Show the active earphones, connection state, battery information, output device, and protection state clearly.
- Give users easy manual controls and a safe way to recover audio.
- Support more than one configured earphone over time without destabilizing the current single-device workflow.
- Make settings organized, searchable, validated, and easy to reset.
- Make tray/background use a first-class experience.
- Add useful notifications and a transparent event history.
- Improve accessibility, keyboard navigation, and scaling.
- Strengthen update and release security.
- Improve engineering quality through tests, linting, CI, and clear architecture boundaries.

### 3.2 Non-goals

Do not turn this app into:

- A full music player or media library manager.
- A generic audio workstation or professional equalizer.
- A Bluetooth driver replacement or device firmware updater.
- A cloud-connected account service.
- A telemetry/analytics product.
- A tool that silently changes system audio beyond the user's configured protection rules.
- A Windows debloater, registry cleaner, or broad system optimizer.

### 3.3 Product principles

1. **Safety before automation:** Never perform an audio change when the app cannot determine the current state confidently.
2. **User intent wins:** A user-initiated change must not be unexpectedly undone by an old saved state.
3. **Explain every action:** State what happened, why it happened, and how to reverse it.
4. **Graceful degradation:** If Bluetooth battery data is unavailable, connection protection should still work where possible.
5. **No false certainty:** Show “Unavailable” or “Not reported by Windows” rather than inventing battery values.
6. **Local-first:** Configuration, history, and logs remain local. Network access is only used for an explicitly enabled update check/download.
7. **Reversible configuration:** Provide reset, backup, and import/export options with validation.
8. **Preserve compatibility:** Existing config files and CLI behavior need migration and regression tests.
9. **Small, reviewable phases:** Avoid one enormous refactor that changes audio, UI, updater, and tray simultaneously.

---

## 4. Recommended Product Structure and Navigation

Replace the two-view experience with a small, coherent desktop information architecture. Keep the navigation understandable and avoid turning every setting into its own page.

### Main navigation

| Page | Purpose | Priority |
|---|---|---|
| **Dashboard** | Live protection status, active earphones, battery, output device, recent events, quick actions | P0 |
| **Devices** | Detect, select, test, name, and configure earphones and output devices | P0 |
| **Automation** | Disconnect/reconnect rules, mute scope, media pause, quiet hours, charging rules | P1 |
| **App Audio** | Configure process-specific mute and future per-app volume behavior | P1 |
| **History** | Battery history, connection events, mute/restore events, alert history | P1 |
| **Settings** | Appearance, notifications, startup, hotkeys, storage, logging, backup, updates | P0 |
| **Help & About** | Troubleshooting, diagnostics, app version, license, links, privacy details | P2 |

Use a persistent left navigation rail/sidebar on normal desktop widths. At narrow window widths, collapse it to icons with accessible labels/tooltips or a compact navigation menu. Keep the current page title and a consistent top-level status indicator visible.

### Global header

Include:

- Product icon and “Audio Guardian”.
- A small, text-labelled protection state: **Protected**, **Standby**, **Paused**, or **Needs attention**.
- Current selected device name where space allows.
- A settings/help entry point only if it does not clutter the header.

Do not use color alone to communicate status. Pair each state with text and a clear icon.

---

## 5. UI / UX Redesign Specification

### 5.1 Overall visual direction

Create a polished, modern Windows utility interface: calm, precise, minimal, and trustworthy. Use subtle depth, well-spaced cards, clean typography, clear hierarchy, and purposeful motion.

The look may take inspiration from modern translucent/glass interfaces, but it must remain readable and native-feeling on Windows. Do not force a fake blur effect where egui cannot render it correctly. Prefer layered surfaces, subtle borders, gentle highlights, controlled transparency, and soft shadows where supported.

### 5.2 Design system

Create shared style helpers/tokens rather than scattering raw `Color32`, margins, and radii throughout view files.

Suggested initial design tokens (adjust after visual implementation):

| Token | Suggested value / behavior |
|---|---|
| Window background | Dark: deep blue-gray/charcoal; Light: soft neutral gray-white |
| Surface | Slightly elevated from the window background |
| Raised surface | Dialogs, menus, selected cards |
| Primary accent | Calm blue or blue-violet, configurable only if practical |
| Success | Muted green with icon and label |
| Warning | Amber with icon and label |
| Danger | Muted red with icon and label |
| Text primary | High-contrast foreground |
| Text secondary | Clearly readable muted foreground |
| Borders | Low-contrast, visible in both themes |
| Corner radius | Consistent medium/large rounded corners; avoid the current tiny 4 px look everywhere |
| Spacing | Consistent 4/8/12/16/24/32 px rhythm |
| Motion | Short, subtle transitions; respect reduced-motion preference if available |

Use a bundled icon set or existing project-compatible icon source. Keep icon rendering consistent; do not use a random mixture of emoji, text symbols, and unrelated icon styles.

### 5.3 Dashboard layout

The dashboard should answer these questions within a few seconds:

- Is Audio Guardian actively protecting me?
- Which earphones is it monitoring?
- Are they connected?
- What is their battery level, and when was it last updated?
- Which output device is currently active?
- What action will happen if the earphones disconnect?
- What happened most recently?

Recommended composition:

**A. Main protection card**
- Large status label and icon.
- Clear explanatory sentence, such as “Monitoring RONiN ECLIPSE. Laptop-speaker protection is armed.”
- A prominent pause/resume protection control.
- A small “Why this state?” explanation or details popover.
- Show when the last state transition occurred.

**B. Earphone card**
- Friendly device name and connection state.
- Overall battery percentage only when it is genuinely available.
- Left/right/case rows only when those values are supported or user-mapped.
- Charging labels only when the OS provides a reliable charging property.
- Last updated time and a refresh action where appropriate.
- A clear “Battery data unavailable” state that does not imply the device is disconnected.

**C. Audio output card**
- Current default output name.
- Current mute state and volume level when accessible.
- “Mute now” and “Unmute now” actions.
- “Test protection” action with a confirmation/feedback result.
- Explicit indication when an output is excluded from protection.

**D. Automation summary**
- Short readable summary of disconnect and reconnect behavior.
- Quiet-hours state if enabled.
- App-specific mute state if enabled.
- Link to edit the related configuration.

**E. Recent activity**
- Last 3–5 useful events, such as connected, disconnected, endpoint muted, state restored, low battery, or an error.
- Each event includes local time and a readable explanation.
- “View history” opens the History page.

### 5.4 Devices page

Build a real graphical device-management flow:

- Scan/list currently detected playback endpoints and relevant Bluetooth devices.
- Distinguish Bluetooth earphones from speakers and unrelated devices where possible.
- Show friendly device name, device category, connection status, and battery availability.
- Let the user select the device to protect.
- Let the user rename the device locally without changing its Windows device name.
- Allow refresh/rescan.
- Provide “Open Windows Bluetooth settings” using the supported Windows settings URI.
- Provide “Test selected device” and explain what the test will do.
- Show device identifier only in an expandable technical-details area; allow copy for troubleshooting.
- Show a clear state when Windows does not expose battery data for a model.
- Offer explicit left/right/case mapping only when automatic classification is ambiguous.

Do not assume every Bluetooth product exposes battery values or separate left/right/case telemetry. Battery data support must remain capability-based.

### 5.5 First-run setup wizard

On first launch, show a short wizard rather than dumping the user into a large settings grid.

Recommended steps:

1. **Welcome:** Explain the problem Audio Guardian prevents and that audio settings are changed locally on this PC.
2. **Find earphones:** Detect candidate devices and show why each is a candidate. Allow rescan and manual selection.
3. **Choose protection behavior:** Explain default output-only mute versus all selected non-earphone outputs. Recommend the safer default.
4. **Choose reconnect behavior:** Explain exactly what state is restored. Do not enable a risky behavior without describing it.
5. **Notifications:** Ask whether disconnect and low-battery notifications should be enabled.
6. **Test:** Perform a safe, reversible test with clear progress and a final result. Avoid unexpectedly interrupting the user's call or media.
7. **Finish:** Show the selected device and protection summary; offer to enable start-on-login.

Requirements:

- Wizard can be skipped and reopened from Settings/Help.
- Every step has Back/Next and a clear current-step indicator.
- Do not require internet, an account, or administrator privileges for normal use.
- Save only validated choices.
- If no device is found, explain how to pair/connect earphones in Windows and allow the user to continue to the dashboard in an unconfigured state.

### 5.6 Settings redesign

Group related settings into clear sections or subpages:

- General
- Protection & Audio
- Battery & Alerts
- Quiet Hours & Automation
- App Audio
- Startup & Background
- Appearance & Accessibility
- Logs & Diagnostics
- Updates
- Backup & Restore

Settings UX requirements:

- Use plain-language labels and short explanations.
- Add tooltips for technical settings.
- Validate values inline and explain the accepted range/format.
- Avoid free-text fields when a dropdown, slider, time picker, or device selector is safer.
- Add a settings search/filter.
- Clearly show unsaved changes and provide Save/Discard where the current persistence model needs it.
- Add “Restore defaults” with a confirmation and an option to preserve device selection where sensible.
- Distinguish basic and advanced settings. Advanced options should be collapsed by default.
- Do not silently save invalid or partially edited values.

### 5.7 History page

Provide a local event history with filters:

- All events
- Device connection/disconnection
- Audio muted/restored
- Battery warnings
- Protection paused/resumed
- Errors and recovery events

Battery history:

- Use real timestamps on the X-axis instead of only elapsed seconds.
- Display gaps when a device has no fresh data; do not draw misleading continuous lines through unknown periods.
- Provide 1 hour / 24 hours / 7 days / 30 days ranges if data retention supports them.
- Make history retention configurable.
- Keep storage bounded and use a ring buffer or efficient structure rather than repeatedly shifting a vector if the retained dataset grows.

### 5.8 Help & About

Include:

- App name, version, build channel, and architecture.
- “Check for updates” state and release notes link.
- Short explanation of how protection works.
- Known Windows/Bluetooth battery limitations.
- Troubleshooting checklist.
- Links to GitHub repository, Issues, Releases, and license when the exact project links are confirmed from the repository.
- Privacy statement: local configuration/logs; explain the update-check network request.
- Copy diagnostics button with sensitive values redacted by default.

---

## 6. Core Behavior and Reliability Improvements

This is the highest-priority engineering area. The app's visual polish is not successful if audio is muted or restored at the wrong time.

### 6.1 Formalize the protection state machine

Replace implicit booleans and loosely related flags with a clearly documented state model. Suggested logical states:

- `Unconfigured`: No earphone/device selected.
- `Initializing`: Windows audio/Bluetooth state is being discovered.
- `MonitoringConnected`: Selected earphones are connected and monitoring is active.
- `MonitoringDisconnected`: Selected earphones are disconnected; protection rules are evaluated.
- `MutedByGuardian`: Audio endpoint(s) were muted by this app.
- `PausedByUser`: User intentionally paused automatic protection.
- `QuietHoursSuppressed`: Protection action is intentionally suppressed by the schedule.
- `NeedsAttention`: A required device/API operation failed or the current state is uncertain.
- `ShuttingDown`: App is stopping and should restore only the state it safely owns.

The UI can combine a primary status with separate flags, but the underlying transition logic must be explicit and testable.

For every transition, record:

- Previous state.
- New state.
- Trigger/reason.
- Relevant selected device ID (redacted in ordinary UI/logs where appropriate).
- Output endpoint(s) affected.
- Whether the app actually changed mute/volume state.
- Timestamp.
- Result or failure.

### 6.2 Safe mute/restore ownership

The app must remember precisely which changes it made.

Required rules:

1. Capture endpoint mute and volume state immediately before the app changes it.
2. Record an ownership marker for every endpoint changed by Audio Guardian.
3. Restore only endpoints that Audio Guardian actually changed.
4. Before restoring, check whether the user has manually changed the endpoint since the app muted it.
5. Do not blindly restore an old volume value over a newer user choice.
6. If the user's current state differs from the app's expected muted state, treat it as a possible manual override and do not overwrite it automatically unless the user explicitly configured that behavior.
7. Remove/expire saved ownership records after successful restore, device removal, or a documented recovery outcome.
8. Handle application shutdown, crash/restart, device removal, and endpoint disappearance safely.
9. If the state cannot be established, show “Needs attention” and prefer not to perform a speculative unmute/mute operation.
10. Provide a clearly visible emergency “Unmute default output” action that performs a direct user-requested action and reports success/failure.

Consider a small local recovery journal if a crash between muting and recording/restoring could leave audio muted. Any journal must be versioned, bounded, and safe to recover; never replay stale state without checking the current endpoint and user intent.

### 6.3 Connection detection and debounce

- Distinguish a real disconnect from a brief Bluetooth transport interruption.
- Add a configurable, conservative disconnect debounce/grace period.
- Do not repeatedly mute/notify while a device flaps between connected/disconnected.
- Ensure exactly one mute action per meaningful disconnect transition.
- Ensure exactly one restore decision per matching reconnect transition.
- Handle sleep/resume, Bluetooth radio off/on, device removal, and default-output changes.
- Detect manual Windows default-output switching and explain whether the selected new output is covered by protection.
- Make polling intervals configurable within validated safe bounds; do not allow aggressive values that waste CPU or overload Windows APIs.

### 6.4 Device identity and multi-device roadmap

First make one selected device reliable. Then extend the data model to multiple configured devices.

For multiple devices:

- Use stable Windows device identifiers as keys, not friendly names alone.
- Allow a user-friendly alias for each device.
- Support a priority/active-device selection rule.
- Define what happens if two configured earphones are connected.
- Avoid racing profile updates when devices connect/disconnect close together.
- Keep independent battery and event histories per device where supported.
- Make the active protection target explicit in the dashboard.
- Migrate the current single-device configuration to the new model without losing selection.

Do not claim simultaneous independent battery visibility unless Windows actually provides the required data.

### 6.5 Battery monitoring correctness

- Separate “device connection state” from “battery data availability”.
- Represent battery value, charging value, source, and timestamp independently.
- Treat missing/unsupported/outdated values as `Unknown`, not `0%`.
- Validate percentages are within 0–100.
- Apply stale-data detection and label stale readings.
- Improve left/right/case classification with explicit user mapping when heuristic detection is uncertain.
- Keep overall battery separate from component values; do not calculate an overall value unless the calculation is documented and technically valid.
- Avoid blocking the audio transition loop during a slow battery query. Use a bounded worker/task or a non-blocking polling design appropriate to the existing architecture.
- Prevent overlapping battery queries.
- Record battery samples only when useful and avoid excessive disk writes.

### 6.6 Low-battery warning behavior

- Show a dashboard warning and optional Windows toast when battery crosses the configured threshold.
- Use hysteresis/de-duplication so the user is not spammed.
- Alert separately for left, right, case, or overall only when those values are reliable.
- Allow warning threshold configuration.
- Allow notification behavior per device/profile.
- Include the actual device/component and last-updated status in the message.
- Do not show a false emergency warning from stale or missing data.

### 6.7 Charging awareness

- Verify which exact property the current code uses and what physical component it describes.
- Label “Earbuds charging” and “Case charging” separately if supported.
- Do not infer laptop charging from earbud battery properties.
- Define the action for charging while disconnected as an explicit user rule, not a hidden side effect.
- Provide independent settings for whether case charging, earbud charging, or reconnect should restore audio.
- Avoid auto-unmute if the source of the charging state is ambiguous or stale.

### 6.8 App-specific audio controls

- Make process configuration editable through the GUI.
- Provide a live list of audio sessions with application name, executable, session state, and current mute/volume where Windows exposes it.
- Let users add/remove an app from automatic mute rules.
- Match by robust process identity/path where appropriate, not only a brittle display name.
- Handle multiple sessions for one process.
- Snapshot and restore each session independently.
- Show processes that are not currently running as configured rules, not errors.
- Make clear that app-specific mute and endpoint mute are separate actions.
- Avoid claiming an app is muted when no active audio session was found.

### 6.9 Manual override and emergency controls

Add a user override behavior:

- “Pause protection for 15 minutes”.
- “Pause until I resume”.
- “Mute now”.
- “Unmute now”.
- “Resume automatic protection”.

When the user manually overrides protection, show the current override and its expiration. The automatic state machine must respect it.

### 6.10 Error handling and recovery

- Replace silent ignored errors with structured results and actionable messages.
- Use user-friendly messages in the GUI and detailed technical causes in logs.
- Handle no default endpoint, endpoint removal, access denied, COM initialization failure, Bluetooth API failure, unavailable battery property, and updater network errors explicitly.
- Do not crash the GUI because one device query failed.
- Add a safe retry path and backoff for recoverable failures.
- Avoid retry loops that consume CPU or flood logs.

---

## 7. Recommended New Features

Prioritized by user value and implementation risk. Do not implement every item in a single change.

### P0 — Essential improvements

1. **Interactive system tray** — Open Dashboard, show/hide window, pause/resume protection, mute/unmute default output, open Settings, and Quit.
2. **Minimize to tray** — Closing/minimizing behavior configurable; make it obvious how to reopen the window and how to fully quit.
3. **Device picker** — Detect and select earphones and playback endpoints through the GUI.
4. **First-run setup wizard** — Guided device selection, protection mode, alerts, and safe test.
5. **Dashboard quick actions** — Pause/resume, mute/unmute, rescan, test protection.
6. **Low-battery desktop alerts** — Complete the current logger-only warning path.
7. **Clear event history** — Show why mute/restore/notification actions happened.
8. **Settings organization** — Sections, advanced options, validation, tooltips, reset.
9. **Fix authoritative shared configuration** — Ensure monitor and GUI observe the same live configuration.
10. **Audio state ownership and manual-override protection** — Prevent stale restoration from overwriting user changes.

### P1 — High-value expansion

11. **Per-device profile editor** — Create, edit, duplicate, activate, and delete profiles.
12. **Automation rules page** — Configure disconnect, reconnect, charging, quiet-hours, and manual-override behavior.
13. **App Audio manager** — Add/remove process rules and inspect live audio sessions.
14. **Battery-history improvements** — Real time axis, stale data, ranges, and bounded retention.
15. **Config backup/export/import** — JSON backup with validation, preview, and recovery copy.
16. **Portable mode** — Optional `--portable` configuration stored beside the executable, with clear precedence rules.
17. **Hotkey configuration** — Allow a user to change the global hotkey and detect collisions; prefer `RegisterHotKey` if suitable after investigation.
18. **Diagnostics screen** — Device detection test, audio endpoint test, notification test, config validation, and log access.
19. **Bluetooth settings shortcut** — Open Windows Bluetooth settings.
20. **Last action details** — Last disconnect, mute, restore, and protection pause timestamps.

### P2 — Advanced / later release

21. **Multiple earphone devices** — Multiple profiles and clear active-device policy.
22. **Per-app volume profiles** — Restore individual session volume levels where Windows supports it and the user opts in.
23. **Event-driven audio endpoint notifications** — Evaluate Core Audio device notification callbacks to complement or reduce polling.
24. **Windows startup/background polish** — Clear startup status, launch minimized, and reliable single-instance behavior.
25. **Installer and uninstaller** — Start-menu shortcut, optional startup entry, clean uninstall, and config preservation choice.
26. **Release notes view** — Show version changes inside the app.
27. **Optional portable diagnostics export** — A sanitized support bundle that excludes sensitive identifiers by default.
28. **Custom accent color** — Only after the core theme is consistent and accessible.
29. **System theme synchronization** — Follow Windows light/dark preference reliably.
30. **Localization foundation** — Move UI strings into a central resource structure before adding translations.

### Feature ideas to avoid unless a clear use case appears

- Cloud accounts or cloud sync.
- Telemetry or usage analytics.
- A full equalizer/audio effects engine.
- A music player.
- Automatic driver/firmware installation.
- Broad registry/system-cleanup actions.
- AI features unrelated to the app's core purpose.

---

## 8. System Tray and Background Experience

The tray must be treated as a core workflow, not decorative branding.

### Tray menu

Suggested entries:

- **Open Audio Guardian**
- Protection: Protected / Paused (disabled status row)
- **Pause protection** / **Resume protection**
- **Mute default output** / **Unmute default output**
- **Rescan devices**
- **Settings**
- **Quit**

Requirements:

- Correct branded icon at multiple Windows DPI sizes.
- Meaningful tooltip showing app name and protection state.
- Left/double click opens or toggles the window according to a documented behavior.
- Menu events are handled on an appropriate thread and communicated safely to the application state.
- Tray shutdown is clean and does not leave detached threads running.
- When the main window is closed to tray, display a one-time explanation or setting so users know the app is still running.
- “Quit” must genuinely stop monitoring and use the safe shutdown/restore rules.
- Avoid a tray menu command that claims success before the audio action has completed.

### Single-instance behavior

Prevent accidental duplicate monitor instances. If a second instance launches:

- Signal the already-running instance to show its window if practical.
- Do not start a second independent mute monitor.
- Provide a clear message if the single-instance handoff fails.

---

## 9. Configuration and Data Migration

### 9.1 Version the configuration

Add an explicit configuration schema version, for example `config_version`. Do not rely on implicit struct defaults as the only migration mechanism.

Migration requirements:

- Read the current unversioned configuration.
- Apply deterministic migrations to the new schema.
- Preserve selected earphone ID/name, thresholds, notification choices, quiet hours, hotkey, app mute list, profiles, and theme.
- Validate every migrated field.
- Create a timestamped backup before replacing a config file.
- Keep a migration log entry without exposing unnecessary device identifiers.
- If migration fails, preserve the original file and start in a safe recoverable state; never overwrite it with defaults silently.

### 9.2 Suggested data separation

Keep the initial implementation simple. Separate persisted user configuration from runtime state and history:

- `Config`: validated user preferences and rules.
- `DeviceRecord`: stable device key, alias, capability information, profile association.
- `RuntimeStatus`: live connection/audio/protection status.
- `SavedEndpointState`: audio state owned by the app, with timestamps and ownership metadata.
- `BatterySample`: timestamped values and source/capability metadata.
- `ActivityEvent`: timestamp, event type, reason, result, and safe display details.

Do not serialize COM pointers, runtime handles, `Instant` values, or thread-owned objects.

### 9.3 Backup and restore

- Export a human-readable JSON backup.
- Import should parse and validate before applying.
- Preview what will change.
- Never restore runtime mute ownership records from an arbitrary backup.
- Create a recovery copy of the current config before applying an import.
- Do not put passwords, tokens, or unnecessary machine identifiers in backups.

---

## 10. Security, Privacy, and Update Improvements

### 10.1 Privacy

- No account or sign-in.
- No telemetry or analytics by default.
- No cloud storage of device details, battery, logs, or configuration.
- Keep logs and history local.
- Explain that update checks contact the project's GitHub Releases endpoint.
- Allow automatic update checks to be disabled.
- Redact device IDs and user-specific paths in copied diagnostics by default.

### 10.2 Updater hardening

The current updater is a security-sensitive area and must not be expanded casually.

Required improvements:

1. Use a reliable semantic-version parser, including pre-release ordering.
2. Validate release metadata, asset name, platform, and architecture.
3. Download only over HTTPS with strict URL/host expectations.
4. Verify a published SHA-256 checksum at minimum; preferably verify a signed manifest or Authenticode signature when release signing is available.
5. Do not execute or replace an update whose integrity check fails.
6. Download to a staging path, verify, then apply through a safe helper/restart process.
7. Make replacement atomic where Windows file semantics allow; retain a rollback path.
8. Handle a locked executable and interrupted download without corrupting the installed application.
9. Show progress, version, release notes, and clear failure messages.
10. Never require administrator privileges unless the installation location explicitly requires them.
11. Keep update checking separate from the monitor/audio state machine.
12. Add tests for version parsing, asset selection, checksum verification, and failure paths.

Do not claim that a checksum proves publisher authenticity. A checksum downloaded from the same compromised release source is an integrity check, not a complete trust guarantee. Prefer a verifiable publisher signature or signed manifest for stronger assurance.

### 10.3 Installation and release

Evaluate an installer such as Inno Setup after build/release reliability is fixed.

Installer expectations:

- Standard-user installation option where possible.
- Start-menu shortcut.
- Optional launch-at-login setting.
- Clear install path and version.
- Uninstaller.
- Explicit choice to keep or remove user settings on uninstall.
- No bundled unrelated software.
- Code signing when a suitable certificate is available; do not falsely claim the binary is signed.

---

## 11. Architecture and Code Quality Plan

### 11.1 Suggested module boundaries

Keep the existing modules where possible, but clarify responsibilities:

```text
src/
  main.rs
  lib.rs
  cli.rs
  config/
    mod.rs
    model.rs
    migration.rs
    persistence.rs
    validation.rs
  app/
    mod.rs
    controller.rs
    runtime.rs
    events.rs
  audio/
    mod.rs
    devices.rs
    endpoint.rs
    state_machine.rs
    state_restore.rs
    session_mute.rs
    hotkey.rs
  battery/
    mod.rs
    query.rs
    model.rs
    worker.rs
  notifications/
    mod.rs
  tray/
    mod.rs
  history/
    mod.rs
    model.rs
    store.rs
  updater/
    mod.rs
    version.rs
    download.rs
    verify.rs
  diagnostics/
    mod.rs
  ui/
    mod.rs
    app.rs
    navigation.rs
    theme.rs
    components/
    pages/
```

This is a target direction, not a mandatory mass file move. Only reorganize when it improves testability and does not create unnecessary churn.

### 11.2 Single source of truth for configuration

- Use one authoritative shared configuration service/state.
- Avoid cloning config into a monitor-owned `Arc` that can diverge.
- Prefer a command/event boundary where the UI submits validated changes and the runtime applies them deliberately.
- Avoid holding a `Mutex` while doing COM calls, disk I/O, network operations, or slow battery queries.
- Keep lock scopes short and document lock ordering where multiple shared locks are unavoidable.

### 11.3 Decouple Windows APIs from business logic

Create small interfaces/traits or adapters around the operations that need to be tested:

- Enumerate output endpoints.
- Read endpoint state.
- Set endpoint mute/volume.
- Read Bluetooth device state/battery properties.
- Send notifications.
- Read/write startup registration.

Use fake implementations in unit tests. Keep unsafe Windows FFI/COM calls confined to small audited modules.

### 11.4 Threading and COM

- Document each thread's COM apartment requirements.
- Initialize COM on every thread that uses COM and uninitialize it correctly.
- Do not move apartment-bound COM interfaces to unrelated threads without the required marshaling strategy.
- Avoid long-running work on the egui UI thread.
- Avoid detached background threads without a shutdown mechanism.
- Use channels or another explicit message-passing design for UI/runtime/tray communication where it reduces shared mutable state.
- Ensure app shutdown joins or safely terminates workers.

### 11.5 Dependency hygiene

- Confirm whether `tokio` and `uuid` are unused before removal.
- Avoid adding a large async runtime if standard threads/channels are sufficient.
- Pin and review dependencies through `Cargo.lock`.
- Prefer maintained, narrowly scoped crates.
- Document why each new dependency is needed.
- Avoid adding a webview/UI framework replacement without a compelling engineering reason.

---

## 12. Accessibility, Responsiveness, and Interaction Quality

- Support keyboard navigation and visible focus states.
- Give icon-only controls accessible labels/tooltips.
- Use text plus icons for status; do not rely only on red/green.
- Maintain readable contrast in dark and light themes.
- Support Windows display scaling and high-DPI monitors.
- Ensure the layout remains usable when resized to the documented minimum size and on smaller laptop displays.
- Avoid fixed-width layouts that clip controls or labels.
- Ensure scrollable pages work without trapping keyboard focus.
- Add confirmation to destructive or disruptive actions only; do not over-confirm harmless navigation.
- Use consistent button hierarchy: primary, secondary, quiet, and destructive.
- Keep loading, empty, error, offline/unavailable, and success states designed—not just the happy path.
- Keep animations subtle and short. Do not animate battery values or status in a way that makes them harder to read.
- Respect reduced-motion settings where feasible.

---

## 13. Testing and Acceptance Criteria

### 13.1 Unit tests

Add tests for:

- Every state-machine transition.
- Disconnect debounce and reconnect handling.
- Duplicate event suppression.
- Quiet hours, including overnight windows and exact boundary times.
- Configuration validation and migration from the current schema.
- Profile matching and fallback behavior.
- Battery percentage validation, stale readings, and unknown values.
- Battery component classification with explicit and ambiguous cases.
- Low-battery threshold and hysteresis.
- Manual override expiry and resume behavior.
- Saved endpoint state ownership and restoration decisions.
- Semantic-version comparison and update asset validation.
- Checksum verification.
- Event-history filtering and retention.

### 13.2 Hardware-independent integration tests

Use fake audio endpoint and Bluetooth providers to simulate:

1. Earphones connected, then disconnected.
2. Disconnect followed by a rapid reconnect inside the debounce window.
3. Earphones reconnect after the app muted speakers.
4. User manually unmutes while protection is active.
5. User changes volume while the endpoint is muted by the app.
6. Default output changes while earphones remain disconnected.
7. Device is removed before restore.
8. Battery becomes unavailable while connection status remains available.
9. Battery data is stale or malformed.
10. Quiet hours suppress an action.
11. Protection is paused and later resumed.
12. Two configured devices connect in succession.
13. A Bluetooth query fails while audio monitoring continues.
14. A notification fails while audio protection continues.

### 13.3 Windows manual test matrix

Test on real Windows 10 and Windows 11 systems where available, including:

- Bluetooth earbuds that expose overall battery only.
- Earbuds that expose left/right/case battery separately.
- Earphones with no battery property exposed to Windows.
- Multiple playback endpoints (laptop speakers, Bluetooth headset, monitor, USB audio).
- Disconnect by powering off the earphones.
- Disconnect by moving out of range.
- Reconnect after the laptop sleeps/resumes.
- Turn Bluetooth off/on.
- Manually switch Windows default output.
- Manually mute/unmute and change volume while Audio Guardian is active.
- Start/stop media playback during disconnect/reconnect.
- Run with notifications disabled.
- Run in headless mode.
- Minimize/close to tray, reopen, and quit.
- Run at 100%, 125%, 150%, and 200% display scaling where possible.
- Upgrade from an existing configuration and uninstall while preserving/removing settings as selected.

### 13.4 Release gates

A release candidate is not ready unless:

- `cargo fmt --check` passes.
- `cargo clippy --all-targets --all-features -- -D warnings` passes, or any justified exception is documented.
- `cargo test` passes.
- Windows CI builds successfully from a clean checkout.
- GUI and headless modes both start and shut down cleanly.
- Core mute/restore tests pass with fake endpoints.
- No stale restore overwrites a manual user change in the tested scenarios.
- Existing config migrates without loss.
- Updater rejects invalid checksums/signatures.
- Tray operations and shutdown work.
- The app provides understandable messages for unavailable battery data and Windows API failures.
- README and release notes reflect what is actually implemented.

---

## 14. CI/CD and Repository Maintenance

Improve the existing GitHub Actions pipeline incrementally:

1. Run `cargo fmt --check`.
2. Run `cargo clippy` with appropriate Windows target/features.
3. Run `cargo test`.
4. Build debug and release on the intended Windows runner.
5. Upload build artifacts for inspection on pull requests or CI runs when useful.
6. Run release packaging only for intentional version tags.
7. Verify the repository-root working directory rather than assuming a nested folder exists.
8. Add a release smoke check that verifies the expected executable and metadata exist.
9. Keep secrets out of logs and workflow output.
10. Pin third-party GitHub Actions to reviewed versions/SHAs according to project policy.
11. Generate SHA-256 checksums for release assets.
12. Publish release notes with known limitations and upgrade notes.

Add repository hygiene:

- Do not ignore `Cargo.lock` for this application binary; commit it so builds are reproducible.
- Keep `target/` and temporary files ignored.
- Add a license file if the project has selected a license.
- Add a contribution guide only if external contributions are intended.
- Add issue templates for bug reports, hardware compatibility, and feature requests where useful.
- Keep screenshots current with the real UI.

---

## 15. Phased Implementation Roadmap

The order below intentionally starts with correctness and architecture, then introduces the new UI. Do not jump to multi-device or decorative work while core restoration remains unsafe.

### Phase 0 — Repository audit and baseline

**Objective:** Establish the real current state before editing.

Tasks:

- Inspect every source file, `Cargo.toml`, `Cargo.lock`, README, CI workflow, release configuration, and existing tests.
- Run `cargo check`, `cargo test`, `cargo fmt --check`, and `cargo clippy` where possible.
- Verify the actual default config values.
- Verify tray call sites and lifecycle.
- Verify GUI/runtime configuration sharing.
- Trace disconnect → mute → reconnect → restore behavior.
- Trace manual user changes while muted.
- Audit COM threading and unsafe FFI boundaries.
- Verify updater download/replacement behavior.
- Record a baseline of warnings, failures, and known hardware limitations.

**Deliverables:** `AUDIT_REPORT.md`, baseline test results, risk list, and a prioritized implementation checklist. No large code changes in this phase.

**Exit criteria:** The agent can explain the real runtime path and identify which source-document statements are accurate, stale, or uncertain.

### Phase 1 — Core safety and correctness

**Objective:** Make automatic mute/restore behavior safe and testable.

Tasks:

- Fix configuration single-source-of-truth issue.
- Formalize state transitions.
- Add endpoint state ownership records.
- Protect user manual changes from stale restoration.
- Add disconnect debounce and duplicate-event prevention.
- Handle missing endpoints/device removal/COM failures.
- Keep battery polling from blocking the audio transition loop.
- Add fake audio/Bluetooth interfaces and transition tests.

**Deliverables:** Refactored/testable core state machine, regression tests, documented state transition table.

**Exit criteria:** Every core transition and manual-override scenario passes automated tests. No user-visible redesign is required yet.

### Phase 2 — UI foundation and navigation

**Objective:** Establish a coherent, maintainable visual system.

Tasks:

- Add shared theme tokens and components.
- Add consistent typography, spacing, panels, cards, buttons, fields, badges, dialogs, and tooltips.
- Add left navigation and responsive layout.
- Implement Dashboard, Devices, Automation, App Audio, History, Settings, Help/About shells.
- Support dark/light/system themes.
- Add keyboard focus and accessibility improvements.

**Deliverables:** A consistent UI shell with functional navigation and no placeholder screens presented as completed functionality.

**Exit criteria:** Pages resize correctly, have loading/empty/error states, and use shared components.

### Phase 3 — Dashboard and onboarding

**Objective:** Make setup and everyday use simple.

Tasks:

- Implement first-run wizard.
- Implement device detection and picker.
- Implement dashboard protection card and live status.
- Add endpoint summary and safe quick actions.
- Add test flow with explicit results.
- Add clear unconfigured and unavailable states.

**Deliverables:** New users can select a device and understand their protection state without editing JSON or using CLI commands.

**Exit criteria:** A clean profile can be configured end-to-end through the GUI.

### Phase 4 — Tray, notifications, and automation

**Objective:** Make background operation useful and predictable.

Tasks:

- Complete tray icon/menu and window visibility behavior.
- Implement minimize-to-tray and single-instance behavior.
- Add low-battery toast and dashboard warning.
- Add pause duration/manual override.
- Add readable automation summary and quiet-hours controls.
- Verify charging source and expose only confirmed charging rules.

**Deliverables:** Functional background app with understandable tray actions and complete notifications.

**Exit criteria:** Tray, GUI, and monitor share consistent state; quit stops all workers cleanly.

### Phase 5 — Device profiles and App Audio

**Objective:** Expose features that already exist in code and expand them safely.

Tasks:

- Add profile CRUD UI.
- Add app mute rule editor and live session viewer.
- Add per-device aliases and profile settings.
- Add profile import/export support through the validated config pipeline.
- Design multi-device data model and migrate current single-device config.
- Implement multi-device support only after single-device tests remain green.

**Deliverables:** Manageable profiles and app-specific rules without direct JSON editing.

**Exit criteria:** Profile selection is deterministic, and a missing/disconnected process never creates a false “muted” status.

### Phase 6 — History, diagnostics, and supportability

**Objective:** Make problems understandable and easier to resolve.

Tasks:

- Add timestamped event history.
- Improve battery chart time axis and retention.
- Add diagnostics and capability reporting.
- Add sanitized support bundle export.
- Add config backup/import preview and restore.
- Add log rotation and clear log location controls.

**Deliverables:** Useful history, diagnostics, and recovery tools.

**Exit criteria:** Common device/API problems can be diagnosed from the UI without exposing unnecessary personal data.

### Phase 7 — Updater, installer, and release engineering

**Objective:** Ship updates safely and consistently.

Tasks:

- Harden semantic version parsing and asset selection.
- Add SHA-256 verification and signature verification where available.
- Implement staged update/rollback behavior.
- Fix and verify CI.
- Add installer/uninstaller and upgrade tests.
- Add release checksums, release notes, and optional signing.

**Deliverables:** Repeatable, verifiable Windows releases.

**Exit criteria:** A corrupted or mismatched update is rejected, and an interrupted update does not destroy the installed app.

### Phase 8 — Final polish and compatibility

**Objective:** Prepare a dependable public release.

Tasks:

- Review UI consistency, spacing, iconography, animations, and responsiveness.
- Verify Windows scaling and keyboard access.
- Test existing config upgrades and all CLI flags.
- Update README, screenshots, FAQ, troubleshooting, and changelog.
- Remove only verified unused dependencies/code.
- Run full regression and hardware test matrix.

**Deliverables:** Release candidate and final release checklist.

**Exit criteria:** Release gates in Section 13.4 pass.

---

## 16. Suggested Release Milestones

| Milestone | Included work | Release intent |
|---|---|---|
| **v2.1 — Reliability** | Config sharing, state ownership, manual override protection, transition tests, core error handling | Make existing protection safer |
| **v2.2 — Modern UI** | Design system, navigation, dashboard, setup wizard, device picker | Make the app easy to use |
| **v2.3 — Background experience** | Tray menu, minimize-to-tray, low-battery alerts, pause controls, history | Make daily use complete |
| **v2.4 — Advanced controls** | Profiles UI, App Audio manager, automation rules, backup/export | Expose and expand existing capabilities |
| **v2.5 — Release quality** | Updater verification, installer, diagnostics, CI/release hardening | Prepare a reliable public release |

Version numbers are proposals. Follow the repository's actual release/tagging policy and do not create tags or releases without explicit project-owner instruction.

---

# 17. Master Prompt for the Coding Agent

Copy the prompt below into the coding agent working on the repository. The agent must first inspect the actual codebase and then implement the roadmap in small, verifiable phases.

---

## MASTER PROMPT — Audio Guardian Rust Upgrade

You are a senior Rust/Windows desktop engineer, Windows Core Audio specialist, product designer, and QA engineer. You are working on the existing **Audio Guardian Rust** project (`audio-auto-mute-rust`). Your job is to improve the real application—not to create a replacement, demo, mockup, or unrelated rewrite.

### A. Understand the project before editing

1. Read the repository's current `agent.md`, README, `Cargo.toml`, `Cargo.lock`, all files under `src/`, assets, CI workflows, and release configuration.
2. Treat the current source code as the final authority. The supplied project documentation may be incomplete or outdated.
3. Trace the real startup flow for GUI and headless mode.
4. Trace the exact device detection, disconnect detection, mute, saved-state, reconnect, and restore paths.
5. Identify all shared state, mutexes, channels, atomics, background threads, COM initialization, and shutdown paths.
6. Verify every known issue in Section 2.5 of this plan. Do not assume a suspected problem is definitely present until the code confirms it.
7. Run available baseline checks and record the exact commands and results.
8. Before changing files, produce `AUDIT_REPORT.md` with:
   - Existing architecture and runtime data flow.
   - Existing feature status verified from code.
   - Confirmed bugs versus unconfirmed risks.
   - Current compiler warnings and test failures.
   - Recommended order of work.
   - Files likely to change in Phase 1.
9. Do not make broad changes during the audit. Do not delete functionality just because it is difficult to understand.

### B. Non-negotiable preservation requirements

Preserve and regression-test all working functionality:

- Automatic mute on qualifying earphone disconnect.
- Safe restore behavior on reconnect, subject to user settings.
- Bluetooth battery monitoring where Windows exposes data.
- Battery warning thresholds.
- Optional notifications and media pause.
- Quiet hours.
- Global hotkey, unless replacing it with a more reliable compatible implementation.
- App-specific mute.
- Per-device profile support.
- Charging-related automation only when the source semantics are verified.
- Start on Windows login.
- GUI and headless/CLI modes.
- Existing command-line flags unless a documented migration is necessary.
- Existing user configuration and settings.
- Existing GitHub update capability, hardened rather than removed.

Never replace real behavior with mock data, fake battery values, hardcoded device status, placeholder buttons, or simulated success messages.

### C. Critical audio-safety rules

Treat audio control as safety-sensitive system behavior.

1. Never blindly unmute an endpoint merely because a reconnect event occurred.
2. Save state only when Audio Guardian is about to change that state.
3. Track exactly which endpoint/session the app changed and what it changed.
4. Before restoring, detect whether the user changed mute or volume after the app's action.
5. Never overwrite a newer user choice with a stale saved state.
6. If the state cannot be verified, do not guess. Report a clear “Needs attention” state.
7. Make the direct user-requested emergency unmute action available and report its actual result.
8. Avoid duplicate mute/restore actions during Bluetooth connection flapping.
9. Handle output endpoint switching and endpoint removal without panics or stale pointer use.
10. Keep Windows COM interfaces within correct apartment/thread lifetimes. Initialize COM on every thread that requires it and use correct marshaling if cross-thread use is unavoidable.
11. Do not hold global mutexes across COM calls, disk access, network access, or long-running work.
12. Ensure app shutdown stops workers and does not leave the system in a state the app created without a safe recovery strategy.

Create a formal state machine and unit tests for its transitions before redesigning the UI.

### D. Product and UX requirements

Create a polished, modern Windows desktop utility experience using the existing Rust/`eframe`/`egui` stack unless an audit proves that a focused alternative is essential.

The design must be:

- Minimal, professional, calm, and easy to understand.
- Consistent in dark, light, and system themes.
- Built from shared design tokens and reusable UI components.
- Responsive to resizing and Windows display scaling.
- Accessible through keyboard navigation, focus indicators, labels, and readable contrast.
- Modern in its use of cards, spacing, hierarchy, icons, borders, subtle depth, and restrained animation.
- Inspired by modern translucent/glass visual language only where egui can render it cleanly; do not sacrifice contrast or performance to imitate blur.

Do not make the product look like a web dashboard pasted into a desktop window. Keep it appropriate for a lightweight Windows system utility.

Implement the navigation and screens described in Sections 4 and 5 of this plan:

1. Dashboard
2. Devices
3. Automation
4. App Audio
5. History
6. Settings
7. Help & About

The Dashboard must immediately communicate protection state, monitored device, connection, battery availability, output endpoint, next automation behavior, and recent events. Include working pause/resume, mute/unmute, rescan, and test actions.

Implement a first-run wizard that guides device selection and protection setup. The wizard must support no-device-found, unsupported battery data, retry, skip, back, and safe test states.

Organize settings into clear sections. Add inline validation, helpful descriptions, advanced settings grouping, a settings search/filter, and safe reset behavior.

### E. Device and battery behavior

- Use stable device identity rather than names alone.
- Provide a graphical device picker and local alias support.
- Show battery data only when available and fresh.
- Never display unknown battery as 0%.
- Clearly distinguish overall, left, right, and case values.
- Make ambiguous component identification configurable by the user.
- Keep battery collection independent from audio mute transition responsiveness.
- Do not claim support for battery or charging telemetry that Windows does not provide for the device.
- Make charging-related rules explicit and ensure the monitored property really refers to the earphones/case, not laptop AC power.
- Implement multi-device support only after the current one-device flow is stable and tested.

### F. System tray and background behavior

Implement a proper tray experience with:

- Branded multi-DPI icon.
- Useful tooltip and protection state.
- Open/show/hide window.
- Pause/resume protection.
- Mute/unmute default output.
- Rescan devices.
- Open Settings.
- Quit.

Support configurable minimize-to-tray behavior and a reliable way to distinguish hiding the window from exiting the process. Implement single-instance behavior so two monitor instances cannot compete to mute/restore devices. Do not report an action as successful before the underlying operation succeeds.

### G. History, notifications, and diagnostics

- Add low-battery notifications with hysteresis and de-duplication.
- Add local event history for connections, disconnections, mute/restore, pause/resume, alerts, and errors.
- Use real timestamps in charts.
- Add bounded history retention and log rotation.
- Add diagnostics for audio endpoints, selected earphones, battery capability, notification test, config validation, and updater status.
- Add a sanitized diagnostic export that redacts device identifiers and user-specific paths by default.
- Keep all user data local. Do not add accounts, telemetry, analytics, cloud sync, or unrelated network dependencies.

### H. Configuration, migration, and recovery

- Establish one authoritative live configuration source shared by UI and monitor.
- Add a schema version and explicit migration from the existing JSON configuration.
- Preserve current user values and selected device.
- Back up config before migration/import.
- Validate imported config before applying it.
- Do not restore runtime audio ownership state from an imported backup.
- Keep configuration, runtime status, device capability data, and event history conceptually separate.
- Provide safe reset, export, and import experiences.
- Optional portable mode must have documented path precedence and must not unexpectedly switch the user's existing configuration location.

### I. Updater, installer, and security

Harden the updater before promoting it as production-safe:

- Robust semantic-version comparison, including pre-releases.
- Strict release asset selection for the current Windows architecture.
- HTTPS-only download and validation of expected release/asset metadata.
- SHA-256 verification at minimum; verify an Authenticode signature or signed manifest when available.
- Explain the trust limitation of an unsigned checksum manifest.
- Staged download, verification, safe replacement/restart, and rollback.
- Safe failure when the executable is locked or a download is interrupted.
- Clear progress and error states.
- No silent execution of unverified binaries.

After the build pipeline is reliable, evaluate an installer/uninstaller with start-menu shortcut, optional startup entry, and a clear choice to retain or remove configuration. Never claim the executable is code-signed unless signing is actually configured and verified.

### J. Engineering standards

- Keep Rust 2024 and the existing framework unless the audit justifies a focused change.
- Keep unsafe Windows API code isolated and documented.
- Use explicit error types/results; avoid silently ignoring important errors.
- Keep UI rendering separate from audio and battery business logic.
- Use message passing or a clear state boundary where it reduces shared mutable state.
- Avoid blocking the UI thread.
- Avoid unbounded channels, unbounded logs, and unbounded history.
- Remove dependencies only after proving they are unused.
- Do not add dependencies without explaining their purpose and maintenance/security impact.
- Do not use `unwrap()`/`expect()` on normal hardware/API failures.
- Keep names, modules, and documentation consistent.
- Do not leave TODO-only implementations, dead buttons, mock screens, or unexplained placeholder content.

### K. Required workflow: one phase at a time

Follow the roadmap in Section 15 exactly unless the audit provides a strong reason to change the order.

For each phase:

1. State the phase objective and files expected to change.
2. Inspect relevant existing code again before editing.
3. Write a concise implementation checklist.
4. Implement only that phase's scope.
5. Run formatting, check, tests, and clippy as available.
6. Add or update tests for every behavior change.
7. Review the diff for unrelated changes, regressions, dead code, and placeholder behavior.
8. Update `agent.md`, README, and relevant technical docs to match the real implementation.
9. Report completed work, files changed, tests run, results, known limitations, and next phase.
10. Stop at the phase boundary and wait for the project owner to approve/ask for the next phase. Do not start the next large phase automatically.

If a command fails because the environment is not Windows or lacks a required target, report that precisely and run the meaningful checks that are available. Do not pretend hardware integration was tested when it was not.

### L. Required deliverables

Maintain these documents as the project evolves:

- `AUDIT_REPORT.md` — findings from actual repository inspection.
- `IMPLEMENTATION_PLAN.md` — current phase status and remaining work.
- `CHANGELOG.md` — user-visible changes by release.
- Updated `agent.md` — accurate architecture, features, commands, limitations, and file map.
- Updated `README.md` — installation, first run, features, troubleshooting, privacy, and release links.
- Tests for state transitions, configuration migration, audio ownership, battery handling, and updater verification.

### M. Definition of done

A feature is complete only when:

- Its real functionality is implemented—not just a UI control.
- It is connected to the actual runtime state.
- It has appropriate success, empty, unavailable, and error states.
- Inputs are validated.
- Relevant unit/integration tests exist.
- Existing features remain functional.
- The docs accurately describe the behavior and limitations.
- No mock data or placeholder action remains.

Start with **Phase 0: repository audit and baseline**. Do not begin the UI redesign or add new feature modules until the real codebase has been inspected and the audio-safety risks have been understood.

---

## 18. First Implementation Task to Give the Agent

After providing the master prompt, give the coding agent this immediate task:

> **Task: Complete Phase 0 only.** Inspect the actual Audio Guardian Rust repository in full. Run the available baseline build, test, formatting, and lint commands. Verify the tray call site, configuration sharing, audio mute/restore ownership, manual user override behavior, COM thread/apartment usage, Bluetooth battery semantics, updater integrity, and current CI workflow. Create `AUDIT_REPORT.md` and a prioritized Phase 1 checklist. Do not perform a large refactor, do not redesign the UI, do not delete existing functionality, and do not claim anything is fixed unless it has been changed and tested. At the end, report exact commands and results, confirmed findings, unresolved risks, and the files to be changed in Phase 1.

This first task prevents an AI coding agent from jumping straight into visual changes while the application's most important behavior still needs verification.

---

## 19. Final Product Quality Checklist

### User experience

- [ ] A first-time user can configure the app without reading technical documentation.
- [ ] The selected earphones and current protection state are always clear.
- [ ] Users can pause/resume protection and manually mute/unmute.
- [ ] Every automatic action has a readable reason.
- [ ] Battery-unavailable and device-not-found states are explained.
- [ ] Tray behavior is discoverable and reliable.
- [ ] All pages work in dark, light, and system themes.
- [ ] UI remains usable when resized and at high DPI.
- [ ] Keyboard focus and accessible labels are present.

### Audio safety

- [ ] Disconnect detection is debounced.
- [ ] Duplicate actions are suppressed.
- [ ] Only app-owned audio changes are automatically restored.
- [ ] Manual user changes are not overwritten by stale state.
- [ ] Endpoint changes/removal are handled safely.
- [ ] COM interfaces remain on valid threads/apartments.
- [ ] Emergency unmute is available.
- [ ] Shutdown is clean and recovery behavior is tested.

### Engineering and release

- [ ] Existing config migrates without data loss.
- [ ] One authoritative runtime configuration is used.
- [ ] No UI thread blocking for hardware/network operations.
- [ ] Unit and integration tests cover state transitions.
- [ ] Windows CI passes from a clean checkout.
- [ ] Formatting and clippy checks pass.
- [ ] Updater verifies integrity before applying updates.
- [ ] Installer/uninstaller behavior is tested if shipped.
- [ ] README, `agent.md`, and changelog match the shipped app.
- [ ] No fake data, dead controls, or unimplemented feature claims remain.

---

**End of document.**
