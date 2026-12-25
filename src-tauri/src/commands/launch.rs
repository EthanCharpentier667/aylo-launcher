//! Commands that start the editor and the game, and show files in the file manager.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use tauri::{AppHandle, Emitter, Manager, Runtime, State};

use crate::AppError;
use crate::install;
use crate::launch::{self, LaunchPlan, Run, RunKind, RunningEngines, RunningProcess};
use crate::projects::{ProjectStore, is_game_folder};
use crate::settings::SettingsStore;
use crate::settings::paths::AppPaths;

use super::projects::PROJECTS_CHANGED;

/// Emitted with the running processes whenever one starts or exits.
pub const RUNNING_CHANGED: &str = "running-changed";
/// Emitted with a `RunEnded` when a started process exits.
pub const RUN_ENDED: &str = "run-ended";

fn emit<R: Runtime, T: serde::Serialize + Clone>(app: &AppHandle<R>, event: &str, payload: T) {
    if let Err(e) = app.emit(event, payload) {
        tracing::warn!("{event} could not be emitted: {e}");
    }
}

/// Starts `kind` for a project and watches it. A server `with_game` stops with the project's last game.
fn launch<R: Runtime>(
    app: &AppHandle<R>,
    project_id: &str,
    kind: RunKind,
    with_game: bool,
) -> Result<RunningProcess, AppError> {
    let store = app.state::<ProjectStore>();
    let settings = app.state::<SettingsStore>();
    let paths = app.state::<AppPaths>();
    let running = app.state::<RunningEngines>();

    let project = store.get(project_id)?;
    if !is_game_folder(&project.path) {
        return Err(AppError::NotFound(format!(
            "The folder of {} is missing: {}. Locate it, or remove the project from the list.",
            project.name,
            project.path.display()
        )));
    }
    let version = project
        .engine
        .clone()
        .ok_or_else(|| AppError::NotFound(format!("{} has no engine version. Choose one first.", project.name)))?;
    let resolved = paths.effective(&settings.get()?);
    let plan = LaunchPlan {
        project_id: project.id.clone(),
        game: project.path.clone(),
        install: install::installed_dir(&resolved.engines_dir, &version)?,
        version,
        kind,
        with_game,
        logs: resolved.logs_dir,
    };

    let started = Instant::now();
    let run = Arc::new(launch::start(&plan)?);
    let process = run.process.clone();
    tracing::info!(pid = process.pid, project = project.id, kind = kind.as_str(), "started");
    running.started(run.clone());
    emit(app, RUNNING_CHANGED, running.list());
    if store.touch(&project.id).is_ok() {
        emit(app, PROJECTS_CHANGED, ());
    }

    let handle = app.clone();
    std::thread::spawn(move || {
        let ended = launch::wait(&run, started);
        tracing::info!(pid = ended.pid, code = ?ended.code, failed_start = ended.failed_start, "exited");
        let running = handle.state::<RunningEngines>();
        running.exited(ended.pid);
        if ended.kind == RunKind::Game {
            stop_all(&running.left_alone(&ended.project_id));
        }
        emit(&handle, RUNNING_CHANGED, running.list());
        emit(&handle, RUN_ENDED, ended);
    });
    Ok(process)
}

/// Stops every run, and logs the ones the system refuses to stop.
fn stop_all(runs: &[Arc<Run>]) {
    for run in runs {
        if let Err(e) = run.stop() {
            tracing::warn!(pid = run.process.pid, "could not be stopped: {e}");
        }
    }
}

/// Opens a project in the editor of its engine version.
///
/// # Errors
///
/// `not_found` when the project, its folder or its engine is missing; `invalid_package` when the editor cannot be
/// started.
#[tauri::command]
pub fn open_in_editor<R: Runtime>(app: AppHandle<R>, project_id: String) -> Result<RunningProcess, AppError> {
    launch(&app, &project_id, RunKind::Editor, false)
}

/// Runs a project's game, or its server with `server`.
///
/// # Errors
///
/// As `open_in_editor`.
#[tauri::command]
pub fn run_game<R: Runtime>(app: AppHandle<R>, project_id: String, server: bool) -> Result<RunningProcess, AppError> {
    let kind = if server { RunKind::Server } else { RunKind::Game };
    launch(&app, &project_id, kind, false)
}

/// Plays a project's game: its server, unless one already runs, and a game that joins it. That server stops when the
/// project's last game closes.
///
/// # Errors
///
/// As `open_in_editor`; nothing is left running.
#[tauri::command]
pub fn play_game<R: Runtime>(app: AppHandle<R>, project_id: String) -> Result<RunningProcess, AppError> {
    let running = app.state::<RunningEngines>();
    if !running.has(&project_id, RunKind::Server) {
        launch(&app, &project_id, RunKind::Server, true)?;
    }
    launch(&app, &project_id, RunKind::Game, false).inspect_err(|_| stop_all(&running.left_alone(&project_id)))
}

/// Stops a project's games, its server, or both without `kind`. What already ended is not an error.
///
/// # Errors
///
/// `invalid_input` for the editor, which may hold unsaved work; `io` when the system refuses.
#[tauri::command]
pub fn stop_game(
    project_id: String,
    kind: Option<RunKind>,
    running: State<'_, RunningEngines>,
) -> Result<(), AppError> {
    let kinds = match kind {
        Some(RunKind::Editor) => {
            return Err(AppError::InvalidInput(
                "The editor may hold unsaved work: close its window instead.".into(),
            ));
        }
        Some(kind) => vec![kind],
        None => vec![RunKind::Game, RunKind::Server],
    };
    for run in kinds.into_iter().flat_map(|kind| running.of(&project_id, kind)) {
        run.stop()?;
    }
    Ok(())
}

/// The editors and games started by the launcher that still run.
#[tauri::command]
#[must_use]
pub fn running_processes(running: State<'_, RunningEngines>) -> Vec<RunningProcess> {
    running.list()
}

/// Shows a file or a folder in the system's file manager.
///
/// # Errors
///
/// `not_found` when it does not exist.
#[tauri::command]
pub fn reveal_in_folder(path: PathBuf) -> Result<(), AppError> {
    launch::reveal(&path)
}

/// Opens the offline manual of an installed version in the browser.
///
/// # Errors
///
/// `not_found` when the version is not installed or has no offline manual.
#[tauri::command]
pub fn open_manual(
    version: String,
    settings: State<'_, SettingsStore>,
    paths: State<'_, AppPaths>,
) -> Result<(), AppError> {
    let engines = paths.effective(&settings.get()?).engines_dir;
    let index = install::installed_dir(&engines, &version)?
        .join("manual")
        .join("index.html");
    if !index.is_file() {
        return Err(AppError::NotFound(format!(
            "Engine {version} has no offline manual. Read it online instead."
        )));
    }
    launch::open_path(&index)
}
