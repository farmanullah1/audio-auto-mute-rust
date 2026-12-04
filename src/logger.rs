use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use tracing_subscriber::prelude::*;
use tracing_subscriber::{EnvFilter, fmt};

pub const DEFAULT_LOG_MAX_BYTES: u64 = 5 * 1024 * 1024;
pub const DEFAULT_LOG_MAX_BACKUPS: usize = 3;

pub fn default_log_path() -> PathBuf {
    crate::config::Config::config_dir().join("audio-guardian.log")
}

/// Rotates `path` if its size exceeds `max_bytes`, keeping up to `max_backups` rotated files
/// (`<path>.1`, `<path>.2`, ...).
pub fn rotate_log_if_needed(
    path: &Path,
    max_bytes: u64,
    max_backups: usize,
) -> std::io::Result<()> {
    let meta = match std::fs::metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    if meta.len() < max_bytes || max_backups == 0 {
        return Ok(());
    }

    for idx in (1..max_backups).rev() {
        let src = PathBuf::from(format!("{}.{}", path.display(), idx));
        let dst = PathBuf::from(format!("{}.{}", path.display(), idx + 1));
        if src.exists() {
            let _ = std::fs::rename(&src, &dst);
        }
    }
    let first_backup = PathBuf::from(format!("{}.1", path.display()));
    if first_backup.exists() {
        let _ = std::fs::remove_file(&first_backup);
    }
    std::fs::rename(path, first_backup)?;
    Ok(())
}

pub fn setup_logger(level: &str, log_file: Option<&str>) {
    match log_file {
        Some(path) => {
            let p = Path::new(path);
            if let Some(parent) = p.parent()
                && !parent.as_os_str().is_empty()
            {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = rotate_log_if_needed(p, DEFAULT_LOG_MAX_BYTES, DEFAULT_LOG_MAX_BACKUPS);
            match OpenOptions::new().create(true).append(true).open(path) {
                Ok(file) => {
                    let filter =
                        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(level));
                    let console_layer = fmt::layer()
                        .with_timer(tracing_subscriber::fmt::time::LocalTime::rfc_3339())
                        .with_target(false)
                        .with_thread_ids(false)
                        .with_file(false)
                        .with_line_number(false)
                        .with_ansi(true)
                        .with_writer(std::io::stdout);
                    let file_layer = fmt::layer()
                        .with_timer(tracing_subscriber::fmt::time::LocalTime::rfc_3339())
                        .with_target(false)
                        .with_thread_ids(false)
                        .with_file(false)
                        .with_line_number(false)
                        .with_ansi(false)
                        .with_writer(file);
                    tracing_subscriber::registry()
                        .with(filter)
                        .with(console_layer)
                        .with(file_layer)
                        .init();
                }
                Err(_) => {
                    let filter =
                        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(level));
                    let console_layer = fmt::layer()
                        .with_timer(tracing_subscriber::fmt::time::LocalTime::rfc_3339())
                        .with_target(false)
                        .with_thread_ids(false)
                        .with_file(false)
                        .with_line_number(false)
                        .with_ansi(true)
                        .with_writer(std::io::stdout);
                    tracing_subscriber::registry()
                        .with(filter)
                        .with(console_layer)
                        .init();
                    tracing::warn!("Failed to open log file: {}", path);
                }
            }
        }
        None => {
            let filter =
                EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(level));
            let console_layer = fmt::layer()
                .with_timer(tracing_subscriber::fmt::time::LocalTime::rfc_3339())
                .with_target(false)
                .with_thread_ids(false)
                .with_file(false)
                .with_line_number(false)
                .with_ansi(true)
                .with_writer(std::io::stdout);
            tracing_subscriber::registry()
                .with(filter)
                .with(console_layer)
                .init();
        }
    }
}

pub fn info(msg: &str) {
    tracing::info!("{}", msg);
}

pub fn warn(msg: &str) {
    tracing::warn!("{}", msg);
}

pub fn error(msg: &str) {
    tracing::error!("{}", msg);
}

pub fn debug(msg: &str) {
    tracing::debug!("{}", msg);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rotate_log_if_needed() {
        let dir = std::env::temp_dir().join("audio_guardian_log_rotate_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log_path = dir.join("test.log");

        std::fs::write(&log_path, vec![b'a'; 128]).unwrap();
        rotate_log_if_needed(&log_path, 64, 2).unwrap();

        assert!(!log_path.exists());
        assert!(PathBuf::from(format!("{}.1", log_path.display())).exists());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
