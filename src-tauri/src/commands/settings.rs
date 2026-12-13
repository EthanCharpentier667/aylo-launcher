//! Commands about the settings and the launcher's folders.

use tauri::{AppHandle, Emitter, Runtime, State};

use crate::AppError;
use crate::settings::paths::{AppPaths, ResolvedPaths};
use crate::settings::{Settings, SettingsPatch, SettingsStore};

/// Emitted with the new [`Settings`] after every change.
pub const SETTINGS_CHANGED: &str = "settings-changed";

/// The current settings.
///
/// # Errors
///
/// When the settings are unavailable after an earlier failure.
#[tauri::command]
pub fn get_settings(store: State<'_, SettingsStore>) -> Result<Settings, AppError> {
    store.get()
}

/// Applies a partial update, saves it and emits `settings-changed`.
///
/// # Errors
///
/// `invalid_input` when a folder cannot be used, `io` when the settings cannot be saved.
#[tauri::command]
pub fn update_settings<R: Runtime>(
    app: AppHandle<R>,
    store: State<'_, SettingsStore>,
    patch: SettingsPatch,
) -> Result<Settings, AppError> {
    let settings = store.update(patch)?;
    tracing::info!(?settings, "settings changed");
    if let Err(e) = app.emit(SETTINGS_CHANGED, &settings) {
        tracing::warn!("settings-changed could not be emitted: {e}");
    }
    Ok(settings)
}

/// The folders in use: engines, projects, cache, logs and config.
///
/// # Errors
///
/// When the settings are unavailable after an earlier failure.
#[tauri::command]
pub fn get_app_paths(paths: State<'_, AppPaths>, store: State<'_, SettingsStore>) -> Result<ResolvedPaths, AppError> {
    Ok(paths.effective(&store.get()?))
}
