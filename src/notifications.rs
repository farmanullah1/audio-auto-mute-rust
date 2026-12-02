use crate::logger;
use std::thread;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    keybd_event, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
};

const VK_MEDIA_PLAY_PAUSE: u8 = 0xB3;

pub fn trigger_media_pause() {
    thread::spawn(|| {
        unsafe {
            let _ = keybd_event(VK_MEDIA_PLAY_PAUSE, 0, KEYEVENTF_EXTENDEDKEY, 0);
            let _ = keybd_event(
                VK_MEDIA_PLAY_PAUSE,
                0,
                KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP,
                0,
            );
        }
        logger::info("Sent Windows Media Pause (VK_MEDIA_PLAY_PAUSE) event.");
    });
}

pub fn show_desktop_notification(title: &str, message: &str) {
    let title_owned = title.to_string();
    let message_owned = message.to_string();
    thread::spawn(move || {
        // Native WinRT toast would go here; for now log the notification
        logger::info(&format!("NOTIFICATION: {} - {}", title_owned, message_owned));
    });
}
