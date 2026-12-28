//! Commands about installed engine versions.

use std::path::PathBuf;
use std::sync::Arc;

use tauri::ipc::Channel;
use tauri::{AppHandle, Emitter, Runtime, State};

use crate::AppError;
use crate::catalog::CatalogService;
use crate::catalog::platform::Platform;
use crate::install::{self, InstallEvent, InstallManager, InstallPlan, InstalledEngine};
use crate::launch::RunningEngines;
use crate::settings::paths::AppPaths;
use crate::settings::{Channels, Settings, SettingsPatch, SettingsStore};

use super::settings::SETTINGS_CHANGED;

/// Emitted with the versions being installed whenever an install starts or ends.
pub const INSTALLS_CHANGED: &str = "installs-changed";
/// Emitted after an engine is installed or uninstalled.
pub const ENGINES_CHANGED: &str = "engines-changed";

fn engines_dir(paths: &AppPaths, settings: &SettingsStore) -> Result<std::path::PathBuf, AppError> {
    Ok(paths.effective(&settings.get()?).engines_dir)
}

fn emit<R: Runtime, T: serde::Serialize + Clone>(app: &AppHandle<R>, event: &str, payload: T) {
    if let Err(e) = app.emit(event, payload) {
        tracing::warn!("{event} could not be emitted: {e}");
    }
}

/// Installs `version`, reporting progress on `on_event`. The first engine installed becomes the default.
///
/// # Errors
///
/// `not_found` or `conflict` for a version that cannot be installed, then any error of the install, `cancelled`
/// included; the same error is also sent as a `failed` event.
#[tauri::command]
pub async fn install_engine<R: Runtime>(
    app: AppHandle<R>,
    version: String,
    on_event: Channel<InstallEvent>,
    manager: State<'_, InstallManager>,
    catalog: State<'_, CatalogService>,
    settings: State<'_, SettingsStore>,
    paths: State<'_, AppPaths>,
) -> Result<InstalledEngine, AppError> {
    let job = manager.begin(&version)?;
    emit(&app, INSTALLS_CHANGED, manager.running());

    let result = async {
        let platform = Platform::current()
            .ok_or_else(|| AppError::Conflict("The engine has no build for this kind of computer.".into()))?;
        let list = catalog
            .get(
                false,
                Channels {
                    preview: true,
                    nightly: true,
                },
            )
            .await?;
        let release = list
            .releases
            .into_iter()
            .find(|r| r.version == version)
            .ok_or_else(|| AppError::NotFound(format!("{version} is not in the list of engine versions.")))?;
        let asset = release.asset.ok_or_else(|| {
            AppError::Conflict(
                release
                    .unavailable
                    .unwrap_or_else(|| format!("{version} cannot be installed here.")),
            )
        })?;
        let plan = InstallPlan {
            version: version.clone(),
            asset,
            platform,
            engines: engines_dir(&paths, &settings)?,
            downloads: paths.cache_dir().join("downloads"),
        };
        let channel = on_event.clone();
        let sink: Arc<dyn Fn(InstallEvent) + Send + Sync> = Arc::new(move |event| {
            let _ = channel.send(event);
        });
        install::install(plan, catalog.client(), job.cancel.clone(), sink).await
    }
    .await;

    drop(job);
    emit(&app, INSTALLS_CHANGED, manager.running());
    let final_event = match &result {
        Ok(engine) => {
            tracing::info!(version, "engine installed");
            if settings.get()?.default_engine.is_none() {
                let updated = settings.set_default_engine(Some(version.clone()))?;
                emit(&app, SETTINGS_CHANGED, updated);
            }
            emit(&app, ENGINES_CHANGED, ());
            InstallEvent::Done { engine: engine.clone() }
        }
        Err(AppError::Cancelled) => {
            tracing::info!(version, "install cancelled");
            InstallEvent::Cancelled
        }
        Err(error) => {
            tracing::warn!(version, kind = error.kind(), "install failed: {error}");
            InstallEvent::Failed { error: error.clone() }
        }
    };
    let _ = on_event.send(final_event);
    result
}

/// Stops the install of `version`; it removes its partial files.
///
/// # Errors
///
/// `not_found` when `version` is not being installed.
#[tauri::command]
pub fn cancel_install(version: String, manager: State<'_, InstallManager>) -> Result<(), AppError> {
    manager.cancel(&version)
}

/// The versions being installed.
#[tauri::command]
#[must_use]
pub fn running_installs(manager: State<'_, InstallManager>) -> Vec<String> {
    manager.running()
}

/// The installed engine versions, newest first.
///
/// # Errors
///
/// When the settings are unavailable.
#[tauri::command]
pub async fn list_installed(
    settings: State<'_, SettingsStore>,
    paths: State<'_, AppPaths>,
) -> Result<Vec<InstalledEngine>, AppError> {
    let engines = engines_dir(&paths, &settings)?;
    tokio::task::spawn_blocking(move || install::list_installed(&engines))
        .await
        .map_err(|e| AppError::Internal(format!("The installed engines could not be listed: {e}.")))
}

/// Whether the engine `version` is older than `than`; false when one of them is not SemVer.
#[tauri::command]
#[must_use]
pub fn is_older_engine(version: String, than: String) -> bool {
    install::is_older(&version, &than)
}

/// Removes an installed version. Refused while it is being installed or while its editor or game runs.
///
/// # Errors
///
/// `conflict` while in use, `not_found` when not installed, `io` when it cannot be removed.
#[tauri::command]
pub async fn uninstall_engine<R: Runtime>(
    app: AppHandle<R>,
    version: String,
    manager: State<'_, InstallManager>,
    running: State<'_, RunningEngines>,
    settings: State<'_, SettingsStore>,
    paths: State<'_, AppPaths>,
) -> Result<(), AppError> {
    if manager.is_installing(&version) {
        return Err(AppError::Conflict(format!(
            "{version} is being installed. Cancel the install first."
        )));
    }
    if running.is_running(&version) {
        return Err(AppError::Conflict(format!(
            "The editor or a game of {version} is running. Close it, then uninstall."
        )));
    }
    let engines = engines_dir(&paths, &settings)?;
    let target = version.clone();
    tokio::task::spawn_blocking(move || install::uninstall(&engines, &target))
        .await
        .map_err(|e| AppError::Internal(format!("The uninstall stopped unexpectedly: {e}.")))??;
    tracing::info!(version, "engine uninstalled");
    if settings.get()?.default_engine.as_deref() == Some(version.as_str()) {
        let updated = settings.set_default_engine(None)?;
        emit(&app, SETTINGS_CHANGED, updated);
    }
    emit(&app, ENGINES_CHANGED, ());
    Ok(())
}

/// Refuses while an install or an engine runs: what changes folders must not pull one from under them.
///
/// # Errors
///
/// [`AppError::Conflict`] while one does.
pub fn ensure_idle(manager: &InstallManager, running: &RunningEngines, what: &str) -> Result<(), AppError> {
    if !manager.running().is_empty() {
        return Err(AppError::Conflict(format!(
            "An engine is being installed. Wait for it or cancel it, then {what}."
        )));
    }
    if !running.list().is_empty() {
        return Err(AppError::Conflict(format!(
            "An editor or a game is running. Close it, then {what}."
        )));
    }
    Ok(())
}

/// Changes the engines folder (`null`: back to the default). With `move_installed`, the installed versions move to
/// the new folder; otherwise they stay where they are and the launcher no longer lists them.
///
/// # Errors
///
/// `conflict` while an install or an engine runs, or when the new folder already has one of the versions;
/// `invalid_input` for a folder that cannot be used; `io` when a move fails (the engines stay where they were).
#[tauri::command]
pub async fn set_engines_dir<R: Runtime>(
    app: AppHandle<R>,
    dir: Option<PathBuf>,
    move_installed: bool,
    manager: State<'_, InstallManager>,
    running: State<'_, RunningEngines>,
    settings: State<'_, SettingsStore>,
    paths: State<'_, AppPaths>,
) -> Result<Settings, AppError> {
    ensure_idle(&manager, &running, "change the engines folder")?;
    let patch = SettingsPatch {
        engines_dir: Some(dir),
        ..SettingsPatch::default()
    };
    let from = engines_dir(&paths, &settings)?;
    let to = paths.effective(&settings.preview(patch.clone())?).engines_dir;
    if move_installed {
        let (source, target) = (from.clone(), to.clone());
        tokio::task::spawn_blocking(move || install::relocate::move_installed(&source, &target))
            .await
            .map_err(|e| AppError::Internal(format!("The move stopped unexpectedly: {e}.")))??;
    }
    let mut updated = match settings.update(patch) {
        Ok(updated) => updated,
        Err(error) => {
            if move_installed && let Err(e) = install::relocate::move_installed(&to, &from) {
                tracing::error!("the engines could not be moved back: {e}");
            }
            return Err(error);
        }
    };
    tracing::info!(?to, move_installed, "engines folder changed");
    if let Some(version) = updated.default_engine.clone()
        && install::installed_dir(&to, &version).is_err()
    {
        updated = settings.set_default_engine(None)?;
    }
    emit(&app, SETTINGS_CHANGED, updated.clone());
    emit(&app, ENGINES_CHANGED, ());
    Ok(updated)
}

/// Makes `version` the default engine of new projects, or clears it with `null`.
///
/// # Errors
///
/// `not_found` when `version` is not installed.
#[tauri::command]
pub fn set_default_engine<R: Runtime>(
    app: AppHandle<R>,
    version: Option<String>,
    settings: State<'_, SettingsStore>,
    paths: State<'_, AppPaths>,
) -> Result<Settings, AppError> {
    if let Some(version) = &version {
        install::check_version(version)?;
        let dir = install::engine_dir(&engines_dir(&paths, &settings)?, version);
        install::read_installed(&dir).map_err(|_| AppError::NotFound(format!("{version} is not installed.")))?;
    }
    let updated = settings.set_default_engine(version)?;
    emit(&app, SETTINGS_CHANGED, updated.clone());
    Ok(updated)
}
