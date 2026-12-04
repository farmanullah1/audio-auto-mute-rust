use crate::logger;
use std::thread;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, keybd_event,
};

const VK_MEDIA_PLAY_PAUSE: u8 = 0xB3;

pub fn trigger_media_pause() {
    thread::spawn(|| {
        unsafe {
            keybd_event(VK_MEDIA_PLAY_PAUSE, 0, KEYEVENTF_EXTENDEDKEY, 0);
            keybd_event(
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
        // Use Windows toast notifications via PowerShell (WinRT)
        let ps_script = format!(
            "$ErrorActionPreference = 'SilentlyContinue'; \
             [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null; \
             $template = [Windows.UI.Notifications.ToastTemplateType]::ToastText02; \
             $toastXml = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent($template); \
             $textElements = $toastXml.GetElementsByTagName('text'); \
             $textElements.Item(0).AppendChild($toastXml.CreateTextNode('{}')); \
             $textElements.Item(1).AppendChild($toastXml.CreateTextNode('{}')); \
             $toast = [Windows.UI.Notifications.ToastNotification]::new($toastXml); \
             $notifier = [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('Audio Guardian'); \
             $notifier.Show($toast)",
            title_owned.replace("'", "''"),
            message_owned.replace("'", "''")
        );
        let result = std::process::Command::new("powershell")
            .args([
                "-ExecutionPolicy",
                "Bypass",
                "-NoProfile",
                "-Command",
                &ps_script,
            ])
            .output();

        match result {
            Ok(output) => {
                if output.status.success() {
                    logger::info(&format!(
                        "Toast notification shown: {} - {}",
                        title_owned, message_owned
                    ));
                } else {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    logger::warn(&format!("Toast notification failed: {}", stderr));
                }
            }
            Err(e) => {
                logger::warn(&format!("Failed to execute toast notification: {}", e));
            }
        }
    });
}
