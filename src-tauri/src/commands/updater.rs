//! Commands about the launcher's own updates.

use tauri::{AppHandle, Runtime, State};

use crate::AppError;
use crate::updater::{UpdateService, UpdateStatus};

/// Where the launcher's update stands.
#[tauri::command]
#[must_use]
pub fn update_status(service: State<'_, UpdateService>) -> UpdateStatus {
    service.status()
}

/// Looks for an update now, and downloads it when there is one. A failure is in the status, not an error.
///
/// # Errors
///
/// Never fails; it returns a `Result` like every async command.
#[tauri::command]
pub async fn check_for_update<R: Runtime>(
    app: AppHandle<R>,
    service: State<'_, UpdateService>,
) -> Result<UpdateStatus, AppError> {
    Ok(service.check(&app).await)
}

/// Installs the downloaded update, then restarts the launcher on the new version.
///
/// # Errors
///
/// `not_found` when no update is ready; the errors of the install, after which the launcher keeps running.
#[tauri::command]
pub fn install_update<R: Runtime>(app: AppHandle<R>, service: State<'_, UpdateService>) -> Result<(), AppError> {
    service.install()?;
    app.restart()
}
