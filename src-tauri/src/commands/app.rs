//! Commands about the launcher itself.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Runtime, State};
use tauri_plugin_dialog::DialogExt;

use crate::AppError;
use crate::launch;
use crate::settings::SettingsStore;
use crate::settings::paths::AppPaths;

/// The answer of [`ping`].
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Pong {
    /// The launcher's version (D11).
    pub version: String,
}

/// Checks that the backend answers, and returns the launcher's version.
///
/// # Errors
///
/// Never fails; it returns a `Result` like every command.
#[tauri::command]
pub fn ping() -> Result<Pong, AppError> {
    Ok(Pong {
        version: env!("CARGO_PKG_VERSION").to_owned(),
    })
}

/// Asks the user for a folder with the system's picker, opened from Rust so the webview needs no dialog permission
/// (D3). `None` when the user cancels.
///
/// # Errors
///
/// `internal` when the picker cannot answer.
#[tauri::command]
pub async fn pick_folder<R: Runtime>(
    app: AppHandle<R>,
    title: String,
    start: Option<PathBuf>,
) -> Result<Option<PathBuf>, AppError> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    let mut dialog = app.dialog().file().set_title(title);
    if let Some(start) = start.filter(|dir| dir.is_dir()) {
        dialog = dialog.set_directory(start);
    }
    dialog.pick_folder(move |folder| {
        let _ = sender.send(folder);
    });
    let folder = receiver
        .await
        .map_err(|_| AppError::Internal("The folder picker closed without an answer.".into()))?;
    folder
        .map(|path| {
            path.into_path()
                .map_err(|e| AppError::Internal(format!("The chosen folder cannot be used: {e}.")))
        })
        .transpose()
}

static STARTED: OnceLock<Instant> = OnceLock::new();
static READY: AtomicBool = AtomicBool::new(false);

/// Remembers when the process started, to log how long the first screen takes.
pub fn mark_start() {
    let _ = STARTED.set(Instant::now());
}

/// The time since [`mark_start`] the first time it is asked, then `None`: a reload of the webview is not a start.
fn first_ready() -> Option<Duration> {
    if READY.swap(true, Ordering::SeqCst) {
        return None;
    }
    STARTED.get().map(Instant::elapsed)
}

/// Called by the webview once its first screen shows: logs the cold start time (the target is under 1.5 s).
#[tauri::command]
pub fn app_ready() {
    if let Some(elapsed) = first_ready() {
        tracing::info!(ms = elapsed.as_millis(), "the first screen shows");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_returns_the_crate_version() {
        let pong = ping().unwrap();
        assert_eq!(pong.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(
            serde_json::to_value(&pong).unwrap(),
            serde_json::json!({ "version": pong.version })
        );
    }

    #[test]
    fn only_the_first_screen_counts() {
        mark_start();
        assert!(first_ready().is_some());
        assert!(first_ready().is_none());
    }
}

/// Opens a web page (an `https` link) in the default browser.
///
/// # Errors
///
/// `invalid_input` for another kind of link, `io` when the browser cannot be started.
#[tauri::command]
pub fn open_url(url: String) -> Result<(), AppError> {
    launch::open_url(&url)
}

/// Opens the launcher's logs folder in the file manager.
///
/// # Errors
///
/// `io` when the folder cannot be made or opened.
#[tauri::command]
pub fn open_logs(paths: State<'_, AppPaths>, settings: State<'_, SettingsStore>) -> Result<(), AppError> {
    let logs = paths.effective(&settings.get()?).logs_dir;
    std::fs::create_dir_all(&logs)?;
    launch::open_path(&logs)
}
