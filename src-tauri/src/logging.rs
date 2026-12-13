//! Logs to a file in `<app data>/logs/`, one per day, the last 7 kept. Also to the terminal in development builds.

use std::path::Path;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, fmt};

use crate::AppError;

/// Keeps the log writer alive; dropping it flushes the last lines. Managed as Tauri state.
pub struct LogGuard(#[allow(dead_code)] WorkerGuard);

/// Starts logging into `dir`. `RUST_LOG` overrides the level (`info` by default, `debug` for the launcher).
///
/// # Errors
///
/// When the logs folder cannot be created.
pub fn init(dir: &Path) -> Result<LogGuard, AppError> {
    std::fs::create_dir_all(dir)?;
    let appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("launcher")
        .filename_suffix("log")
        .max_log_files(7)
        .build(dir)
        .map_err(|e| AppError::Internal(format!("The log file could not be opened: {e}.")))?;
    let (writer, guard) = tracing_appender::non_blocking(appender);

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,aylo_launcher_lib=debug"));
    let file = fmt::layer().with_writer(writer).with_ansi(false);
    let terminal = cfg!(debug_assertions).then(fmt::layer);
    // A second init (in tests) keeps the first subscriber; that is fine.
    let _ = tracing_subscriber::registry()
        .with(filter)
        .with(file)
        .with(terminal)
        .try_init();
    Ok(LogGuard(guard))
}
