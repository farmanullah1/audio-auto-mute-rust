use crate::audio::devices::{get_default_render_device, get_endpoint_volume};
use crate::logger;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

const VK_CONTROL: i32 = 0x11;
const VK_MENU: i32 = 0x12; // ALT
const VK_M: i32 = 0x4D;

static HOTKEY_PRESSED: AtomicBool = AtomicBool::new(false);

pub fn start_hotkey_polling() -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut ctrl_alt_m_pressed = false;
        loop {
            let ctrl = unsafe { GetAsyncKeyState(VK_CONTROL) } < 0;
            let alt = unsafe { GetAsyncKeyState(VK_MENU) } < 0;
            let m = unsafe { GetAsyncKeyState(VK_M) } < 0;

            let pressed = ctrl && alt && m;
            if pressed && !ctrl_alt_m_pressed {
                // Hotkey just pressed
                ctrl_alt_m_pressed = true;
                HOTKEY_PRESSED.store(true, Ordering::SeqCst);
                if let Err(e) = toggle_default_mute() {
                    logger::warn(&format!("Hotkey toggle error: {}", e));
                }
            } else if !pressed {
                ctrl_alt_m_pressed = false;
            }

            thread::sleep(Duration::from_millis(100));
        }
    })
}

pub fn check_hotkey() -> bool {
    HOTKEY_PRESSED.swap(false, Ordering::SeqCst)
}

fn toggle_default_mute() -> windows::core::Result<()> {
    let enumerator = crate::audio::devices::get_device_enumerator()?;
    let (def_id, _) = get_default_render_device(&enumerator);
    match def_id {
        Some(id) => {
            let handle = get_endpoint_volume(&enumerator, &id);
            if let Some(vol) = handle {
                let is_muted = vol.GetMute().unwrap_or(false);
                let _ = vol.SetMute(!is_muted);
                let new_state = if !is_muted { "muted" } else { "unmuted" };
                logger::info(&format!("Hotkey: default audio device {}", new_state));
                crate::notifications::show_desktop_notification(
                    "Audio Guardian",
                    &format!("Default audio device {}", new_state),
                );
            }
        }
        None => {
            logger::warn("Hotkey: no default audio device found");
        }
    }
    Ok(())
}
