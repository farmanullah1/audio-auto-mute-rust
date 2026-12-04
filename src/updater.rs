//! Hardened GitHub Releases updater with semantic-version comparison,
//! HTTPS/host validation, SHA-256 checksum verification, and staged rollback.

use crate::logger;
use std::cmp::Ordering;
use std::path::Path;
use std::process::Command;
use std::thread;

const GITHUB_OWNER: &str = "farmanullah1";
const GITHUB_REPO: &str = "audio-auto-mute-rust";
const ALLOWED_HOSTS: &[&str] = &[
    "github.com",
    "api.github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateInfo {
    pub latest_version: String,
    pub download_url: String,
    pub checksum_url: Option<String>,
    pub has_update: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre_release: Option<String>,
}

impl SemVer {
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim().trim_start_matches('v').trim_start_matches('V');
        let (core, pre) = match trimmed.split_once('-') {
            Some((c, p)) if !p.is_empty() => (c, Some(p.to_string())),
            _ => (trimmed, None),
        };
        let parts: Vec<&str> = core.split('.').collect();
        if parts.is_empty() || parts.len() > 3 {
            return None;
        }
        let major = parts[0].parse::<u64>().ok()?;
        let minor = parts.get(1).unwrap_or(&"0").parse::<u64>().ok()?;
        let patch = parts.get(2).unwrap_or(&"0").parse::<u64>().ok()?;
        Some(Self {
            major,
            minor,
            patch,
            pre_release: pre,
        })
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (&self.pre_release, &other.pre_release) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            })
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Returns true if `candidate` is strictly newer than `current` using SemVer ordering.
pub fn is_newer_version(candidate: &str, current: &str) -> bool {
    match (SemVer::parse(candidate), SemVer::parse(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

/// Validates that a download URL uses HTTPS and points to an expected GitHub host.
pub fn is_trusted_release_url(url: &str) -> bool {
    let trimmed = url.trim();
    let Some(rest) = trimmed.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split('/').next().unwrap_or("").to_lowercase();
    ALLOWED_HOSTS.iter().any(|allowed| host == *allowed)
}

/// Selects the portable executable asset and optional SHA-256 checksum asset from
/// `(name, browser_download_url)` pairs.
pub fn select_release_assets(assets: &[(String, String)]) -> Option<(String, Option<String>)> {
    let exe_url = assets
        .iter()
        .find(|(name, url)| {
            let lower = name.to_lowercase();
            lower.ends_with(".exe")
                && !lower.contains("setup")
                && !lower.contains("installer")
                && is_trusted_release_url(url)
        })
        .map(|(_, url)| url.clone())?;

    let checksum_url = assets
        .iter()
        .find(|(name, url)| {
            let lower = name.to_lowercase();
            (lower.ends_with(".sha256") || lower.contains("checksum"))
                && is_trusted_release_url(url)
        })
        .map(|(_, url)| url.clone());

    Some((exe_url, checksum_url))
}

/// Extracts a 64-character hex SHA-256 digest from checksum text (matching `filename` if present).
pub fn parse_sha256_from_text(text: &str, expected_filename: &str) -> Option<String> {
    let target_lower = expected_filename.to_lowercase();
    let mut fallback: Option<String> = None;

    for line in text.lines() {
        let line_lower = line.to_lowercase();
        let hex_token = line
            .split(|c: char| !c.is_ascii_hexdigit())
            .find(|tok| tok.len() == 64)
            .map(|tok| tok.to_lowercase());

        if let Some(hash) = hex_token {
            if line_lower.contains(&target_lower) {
                return Some(hash);
            }
            if fallback.is_none() {
                fallback = Some(hash);
            }
        }
    }
    fallback
}

pub fn check_for_updates(current_version: &str) -> Option<UpdateInfo> {
    let ps_cmd = format!(
        "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
         $resp = Invoke-RestMethod -Uri 'https://api.github.com/repos/{}/{}/releases/latest' -TimeoutSec 10; \
         $assets = ($resp.assets | ForEach-Object {{ $_.name + '=' + $_.browser_download_url }}) -join ';'; \
         Write-Output ($resp.tag_name + '|' + $assets)",
        GITHUB_OWNER, GITHUB_REPO
    );

    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &ps_cmd,
        ])
        .output();

    match output {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let (tag, assets_raw) = stdout.trim().split_once('|')?;
            let latest_version = tag.trim().trim_start_matches('v').to_string();

            let assets: Vec<(String, String)> = assets_raw
                .split(';')
                .filter_map(|pair| {
                    let (n, u) = pair.split_once('=')?;
                    Some((n.trim().to_string(), u.trim().to_string()))
                })
                .collect();

            let (download_url, checksum_url) = select_release_assets(&assets)?;
            if is_newer_version(&latest_version, current_version) {
                logger::info(&format!(
                    "Update available: {} -> {}",
                    current_version, latest_version
                ));
                Some(UpdateInfo {
                    latest_version,
                    download_url,
                    checksum_url,
                    has_update: true,
                })
            } else {
                logger::info(&format!("Already on latest version: {}", current_version));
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

fn compute_file_sha256(path: &Path) -> Result<String, String> {
    let escaped = path.to_string_lossy().replace('\'', "''");
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &format!(
                "(Get-FileHash -Algorithm SHA256 -LiteralPath '{}').Hash",
                escaped
            ),
        ])
        .output()
        .map_err(|e| format!("Failed to run Get-FileHash: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "Get-FileHash failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let hash = String::from_utf8_lossy(&output.stdout)
        .trim()
        .to_lowercase();
    if hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(hash)
    } else {
        Err(format!("Unexpected SHA-256 output: {}", hash))
    }
}

/// Download, verify SHA-256 checksum, and stage update with rollback backup.
/// Refuses to execute any binary without a trusted HTTPS URL and matching SHA-256 checksum.
pub fn download_and_apply_update(download_url: &str, checksum_url: Option<&str>) {
    if !is_trusted_release_url(download_url) {
        logger::error("Refusing update: untrusted or non-HTTPS download URL");
        return;
    }
    let Some(cs_url) = checksum_url.filter(|u| is_trusted_release_url(u)) else {
        logger::error("Refusing update: no trusted SHA-256 checksum asset found for release");
        return;
    };

    let url = download_url.to_string();
    let cs_url = cs_url.to_string();

    thread::spawn(move || {
        logger::info("Downloading update and checksum manifest...");
        let staging_dir = std::env::temp_dir().join("audio-guardian-update");
        if let Err(e) = std::fs::create_dir_all(&staging_dir) {
            logger::warn(&format!("Failed to create staging dir: {}", e));
            return;
        }
        let staged_exe = staging_dir.join("audio-auto-mute-rust.staged.exe");
        let staged_cs = staging_dir.join("checksums.txt");

        let dl_script = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             Invoke-WebRequest -Uri '{}' -OutFile '{}' -TimeoutSec 120; \
             Invoke-WebRequest -Uri '{}' -OutFile '{}' -TimeoutSec 30",
            url.replace('\'', "''"),
            staged_exe.to_string_lossy().replace('\'', "''"),
            cs_url.replace('\'', "''"),
            staged_cs.to_string_lossy().replace('\'', "''"),
        );

        let output = Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &dl_script,
            ])
            .output();

        match output {
            Ok(out) if out.status.success() => {}
            Ok(out) => {
                logger::warn(&format!(
                    "Update download failed: {}",
                    String::from_utf8_lossy(&out.stderr)
                ));
                return;
            }
            Err(e) => {
                logger::warn(&format!("Update download error: {}", e));
                return;
            }
        }

        let cs_text = match std::fs::read_to_string(&staged_cs) {
            Ok(t) => t,
            Err(e) => {
                logger::error(&format!("Failed to read downloaded checksum: {}", e));
                let _ = std::fs::remove_file(&staged_exe);
                return;
            }
        };

        let Some(expected_hash) = parse_sha256_from_text(&cs_text, "audio-auto-mute-rust.exe")
        else {
            logger::error("Refusing update: valid SHA-256 digest not found in checksum manifest");
            let _ = std::fs::remove_file(&staged_exe);
            return;
        };

        let actual_hash = match compute_file_sha256(&staged_exe) {
            Ok(h) => h,
            Err(e) => {
                logger::error(&format!(
                    "Failed to compute SHA-256 of staged binary: {}",
                    e
                ));
                let _ = std::fs::remove_file(&staged_exe);
                return;
            }
        };

        if actual_hash != expected_hash {
            logger::error(&format!(
                "Refusing update: SHA-256 mismatch (expected {}, got {})",
                expected_hash, actual_hash
            ));
            let _ = std::fs::remove_file(&staged_exe);
            return;
        }

        logger::info("SHA-256 checksum verified. Staging replacement with rollback backup...");

        let current_exe = std::env::current_exe()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| "audio-auto-mute-rust.exe".to_string());
        let backup_exe = format!("{}.bak", current_exe);

        let replace_script = format!(
            "Start-Sleep -Seconds 2; \
             try {{ \
               if (Test-Path -LiteralPath '{cur}') {{ Copy-Item -Force -LiteralPath '{cur}' -Destination '{bak}' }}; \
               Move-Item -Force -LiteralPath '{staged}' -Destination '{cur}'; \
               Start-Process -FilePath '{cur}' \
             }} catch {{ \
               if (Test-Path -LiteralPath '{bak}') {{ Copy-Item -Force -LiteralPath '{bak}' -Destination '{cur}' }}; \
               exit 1 \
             }}",
            cur = current_exe.replace('\'', "''"),
            bak = backup_exe.replace('\'', "''"),
            staged = staged_exe.to_string_lossy().replace('\'', "''"),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_comparison_with_prerelease() {
        assert!(is_newer_version("3.0.0", "2.0.0"));
        assert!(is_newer_version("3.0.0", "3.0.0-rc.1"));
        assert!(is_newer_version("3.0.0-rc.2", "3.0.0-rc.1"));
        assert!(!is_newer_version("3.0.0-rc.1", "3.0.0"));
        assert!(!is_newer_version("2.0.0", "2.0.0"));
        assert!(!is_newer_version("invalid", "2.0.0"));
    }

    #[test]
    fn test_trusted_release_url_validation() {
        assert!(is_trusted_release_url(
            "https://github.com/farmanullah1/audio-auto-mute-rust/releases/download/v3.0.0/audio-auto-mute-rust.exe"
        ));
        assert!(is_trusted_release_url(
            "https://objects.githubusercontent.com/some/asset.exe"
        ));
        assert!(!is_trusted_release_url(
            "http://github.com/farmanullah1/audio-auto-mute-rust/releases/download/v3.0.0/audio-auto-mute-rust.exe"
        ));
        assert!(!is_trusted_release_url("https://evil.example.com/app.exe"));
    }

    #[test]
    fn test_select_release_assets_and_parse_sha256() {
        let assets = vec![
            (
                "AudioGuardianRust-Setup-v3.0.0.exe".to_string(),
                "https://github.com/farmanullah1/audio-auto-mute-rust/releases/download/v3.0.0/AudioGuardianRust-Setup-v3.0.0.exe".to_string(),
            ),
            (
                "audio-auto-mute-rust.exe".to_string(),
                "https://github.com/farmanullah1/audio-auto-mute-rust/releases/download/v3.0.0/audio-auto-mute-rust.exe".to_string(),
            ),
            (
                "checksums.sha256".to_string(),
                "https://github.com/farmanullah1/audio-auto-mute-rust/releases/download/v3.0.0/checksums.sha256".to_string(),
            ),
        ];
        let (exe, cs) = select_release_assets(&assets).unwrap();
        assert!(exe.ends_with("audio-auto-mute-rust.exe"));
        assert!(cs.unwrap().ends_with("checksums.sha256"));

        let sample = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  AudioGuardianRust-Setup-v3.0.0.exe\n\
                      bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb  audio-auto-mute-rust.exe\n";
        let hash = parse_sha256_from_text(sample, "audio-auto-mute-rust.exe").unwrap();
        assert_eq!(
            hash,
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
        );
    }
}
