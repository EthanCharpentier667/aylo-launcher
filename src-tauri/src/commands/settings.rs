//! Commands about the settings and the launcher's folders.

use tauri::{AppHandle, Emitter, Runtime, State};

use super::install::{ENGINES_CHANGED, ensure_idle};
use super::projects::PROJECTS_CHANGED;
use crate::AppError;
use crate::install::InstallManager;
use crate::launch::RunningEngines;
use crate::projects::ProjectStore;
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

/// Resets the launcher's data: the settings go back to their defaults, the list of projects is emptied and the
/// download cache deleted. Installed engines, logs and game folders stay on disk.
///
/// # Errors
///
/// `conflict` while an install or an engine runs, `io` when a file cannot be written or deleted.
#[tauri::command]
pub fn reset_launcher<R: Runtime>(
    app: AppHandle<R>,
    manager: State<'_, InstallManager>,
    running: State<'_, RunningEngines>,
    store: State<'_, SettingsStore>,
    projects: State<'_, ProjectStore>,
    paths: State<'_, AppPaths>,
) -> Result<Settings, AppError> {
    ensure_idle(&manager, &running, "reset the launcher")?;
    let settings = store.replace(Settings::default())?;
    projects.clear()?;
    let cache = paths.effective(&settings).cache_dir;
    if cache.exists() {
        std::fs::remove_dir_all(&cache)?;
    }
    std::fs::create_dir_all(&cache)?;
    tracing::info!("launcher reset");
    for (event, payload) in [
        (SETTINGS_CHANGED, serde_json::to_value(&settings).unwrap_or_default()),
        (PROJECTS_CHANGED, serde_json::Value::Null),
        (ENGINES_CHANGED, serde_json::Value::Null),
    ] {
        if let Err(e) = app.emit(event, payload) {
            tracing::warn!("{event} could not be emitted: {e}");
        }
    }
    Ok(settings)
}
