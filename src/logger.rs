use std::fs::OpenOptions;
use tracing_subscriber::{fmt, EnvFilter};
use tracing_subscriber::prelude::*;

pub fn setup_logger(level: &str, log_file: Option<&str>) {
    match log_file {
        Some(path) => {
            match OpenOptions::new().create(true).append(true).open(path) {
                Ok(file) => {
                    let filter = EnvFilter::try_from_default_env()
                        .unwrap_or_else(|_| EnvFilter::new(level));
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
                    let filter = EnvFilter::try_from_default_env()
                        .unwrap_or_else(|_| EnvFilter::new(level));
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
            let filter = EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new(level));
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
