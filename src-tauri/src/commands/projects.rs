//! Commands about the list of projects.

use std::collections::HashSet;
use std::path::PathBuf;

use tauri::{AppHandle, Emitter, Runtime, State};

use crate::AppError;
use crate::install;
use crate::projects::{Project, ProjectEntry, ProjectStore};
use crate::settings::SettingsStore;
use crate::settings::paths::AppPaths;

/// Emitted after the list of projects changes.
pub const PROJECTS_CHANGED: &str = "projects-changed";

fn changed<R: Runtime>(app: &AppHandle<R>) {
    if let Err(e) = app.emit(PROJECTS_CHANGED, ()) {
        tracing::warn!("{PROJECTS_CHANGED} could not be emitted: {e}");
    }
}

/// The projects with their status (ok, missing folder, missing engine), pinned first, then most recent first.
///
/// # Errors
///
/// When the settings or the list are unavailable.
#[tauri::command]
pub async fn list_projects(
    store: State<'_, ProjectStore>,
    settings: State<'_, SettingsStore>,
    paths: State<'_, AppPaths>,
) -> Result<Vec<ProjectEntry>, AppError> {
    let engines = paths.effective(&settings.get()?).engines_dir;
    let installed: HashSet<String> = tokio::task::spawn_blocking(move || {
        install::list_installed(&engines)
            .into_iter()
            .map(|engine| engine.version)
            .collect()
    })
    .await
    .map_err(|e| AppError::Internal(format!("The installed engines could not be listed: {e}.")))?;
    store.list(&installed)
}

/// Adds the game folder at `path`, with the default engine. Adding a folder already in the list returns it.
///
/// # Errors
///
/// `invalid_input` for a folder without `project.luau`, `not_found` for a folder that does not exist.
#[tauri::command]
pub fn add_project<R: Runtime>(
    app: AppHandle<R>,
    path: PathBuf,
    store: State<'_, ProjectStore>,
    settings: State<'_, SettingsStore>,
) -> Result<Project, AppError> {
    let project = store.add(&path, settings.get()?.default_engine)?;
    tracing::info!(id = project.id, "project added");
    changed(&app);
    Ok(project)
}

/// Forgets a project. Its files stay where they are.
///
/// # Errors
///
/// `not_found` for an unknown id.
#[tauri::command]
pub fn remove_project<R: Runtime>(
    app: AppHandle<R>,
    id: String,
    store: State<'_, ProjectStore>,
) -> Result<(), AppError> {
    store.remove(&id)?;
    tracing::info!(id, "project removed from the list");
    changed(&app);
    Ok(())
}

/// Points a project at its folder's new place.
///
/// # Errors
///
/// Those of `add_project`, `conflict` when another project uses the folder, `not_found` for an unknown id.
#[tauri::command]
pub fn relocate_project<R: Runtime>(
    app: AppHandle<R>,
    id: String,
    path: PathBuf,
    store: State<'_, ProjectStore>,
) -> Result<Project, AppError> {
    let project = store.relocate(&id, &path)?;
    changed(&app);
    Ok(project)
}

/// Sets the engine version a project opens with.
///
/// # Errors
///
/// `invalid_input` for a version that is not SemVer, `not_found` for an unknown id.
#[tauri::command]
pub fn set_project_engine<R: Runtime>(
    app: AppHandle<R>,
    id: String,
    version: String,
    store: State<'_, ProjectStore>,
) -> Result<Project, AppError> {
    let project = store.set_engine(&id, &version)?;
    changed(&app);
    Ok(project)
}

/// Records that a project was just opened.
///
/// # Errors
///
/// `not_found` for an unknown id.
#[tauri::command]
pub fn touch_project<R: Runtime>(
    app: AppHandle<R>,
    id: String,
    store: State<'_, ProjectStore>,
) -> Result<Project, AppError> {
    let project = store.touch(&id)?;
    changed(&app);
    Ok(project)
}

/// Pins a project to the top of the list, or unpins it.
///
/// # Errors
///
/// `not_found` for an unknown id.
#[tauri::command]
pub fn set_project_pinned<R: Runtime>(
    app: AppHandle<R>,
    id: String,
    pinned: bool,
    store: State<'_, ProjectStore>,
) -> Result<Project, AppError> {
    let project = store.set_pinned(&id, pinned)?;
    changed(&app);
    Ok(project)
}
