use crate::logger;
use std::process::Command;
use std::thread;

const GITHUB_OWNER: &str = "farmanullah1";
const GITHUB_REPO: &str = "audio-auto-mute-rust";

pub struct UpdateInfo {
    pub latest_version: String,
    pub download_url: String,
    pub has_update: bool,
}

pub fn check_for_updates(current_version: &str) -> Option<UpdateInfo> {
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &format!(
                "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
                 $resp = Invoke-RestMethod -Uri 'https://api.github.com/repos/{}/{}/releases/latest' -TimeoutSec 10; \
                 $resp.tag_name + '|' + ($resp.assets | Where-Object {{ $_.name -like '*.exe' }} | Select-Object -First 1).browser_download_url",
                GITHUB_OWNER, GITHUB_REPO
            ),
        ])
        .output();

    match output {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let parts: Vec<&str> = stdout.trim().split('|').collect();
            if parts.len() >= 2 {
                let latest_version = parts[0].trim_start_matches('v').to_string();
                let download_url = parts[1].trim().to_string();

                // Simple semver comparison
                if is_newer_version(&latest_version, current_version) {
                    logger::info(&format!(
                        "Update available: {} -> {}",
                        current_version, latest_version
                    ));
                    Some(UpdateInfo {
                        latest_version,
                        download_url,
                        has_update: true,
                    })
                } else {
                    logger::info(&format!("Already on latest version: {}", current_version));
                    None
                }
            } else {
                logger::warn("Failed to parse GitHub API response");
                None
            }
        }
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr);
            logger::warn(&format!(
                "Update check failed (status {}): {}",
                out.status, stderr
            ));
            None
        }
        Err(e) => {
            logger::warn(&format!("Update check error: {}", e));
            None
        }
    }
}

/// Compare two semver versions (without 'v' prefix). Returns true if `a` > `b`.
fn is_newer_version(a: &str, b: &str) -> bool {
    let a_parts: Vec<u32> = a
        .split('.')
        .filter_map(|s| s.trim().parse::<u32>().ok())
        .collect();
    let b_parts: Vec<u32> = b
        .split('.')
        .filter_map(|s| s.trim().parse::<u32>().ok())
        .collect();

    let max_len = a_parts.len().max(b_parts.len());
    for i in 0..max_len {
        let av = a_parts.get(i).unwrap_or(&0);
        let bv = b_parts.get(i).unwrap_or(&0);
        if av != bv {
            return av > bv;
        }
    }
    false
}

/// Download and apply update in background thread
pub fn download_and_apply_update(download_url: &str) {
    let url = download_url.to_string();
    thread::spawn(move || {
        logger::info("Downloading update...");

        let output = Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &format!(
                    "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
                     $tempPath = [System.IO.Path]::GetTempFileName() + '.exe'; \
                     Invoke-WebRequest -Uri '{}' -OutFile $tempPath -TimeoutSec 120; \
                     Write-Output $tempPath",
                    url
                ),
            ])
            .output();

        match output {
            Ok(out) if out.status.success() => {
                let temp_path = String::from_utf8_lossy(&out.stdout).trim().to_string();
                logger::info(&format!("Update downloaded to: {}", temp_path));

                // Create a PowerShell script to replace the running EXE
                let current_exe = std::env::current_exe()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|_| "audio-auto-mute-rust.exe".to_string());

                let replace_script = format!(
                    "Start-Sleep -Seconds 2; \
                     Move-Item -Force -Path '{}' -Destination '{}'; \
                     Start-Process -FilePath '{}'",
                    temp_path, current_exe, current_exe
                );

                let _ = Command::new("powershell")
                    .args([
                        "-NoProfile",
                        "-ExecutionPolicy",
                        "Bypass",
                        "-Command",
                        &replace_script,
                    ])
                    .spawn();

                logger::info("Update applied. Restarting application...");
            }
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr);
                logger::warn(&format!("Update download failed: {}", stderr));
            }
            Err(e) => {
                logger::warn(&format!("Update download error: {}", e));
            }
        }
    });
}

pub fn check_and_notify(current_version: &str) -> Option<UpdateInfo> {
    let info = check_for_updates(current_version);
    if let Some(ref info) = info {
        logger::info(&format!(
            "UPDATE AVAILABLE: {} (current: {})",
            info.latest_version, current_version
        ));
    }
    info
}
