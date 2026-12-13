//! The launcher's own updates (D9): signed bundles and a `latest.json` on this repository's GitHub Releases, checked
//! at start and every 6 hours, downloaded in the background, installed on request or when the launcher quits. The
//! webview only reads the status and asks for a check or an install: the plugin is driven from here (D3).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::AppError;
use crate::settings::SettingsStore;

/// Emitted with the new [`UpdateStatus`] whenever it changes.
pub const UPDATE_STATUS: &str = "update-status";

/// How often a running launcher looks for an update.
pub const CHECK_EVERY: Duration = Duration::from_hours(6);

/// An error as the status carries it: its kind and a message for the user.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct StatusError {
    pub kind: &'static str,
    pub message: String,
}

impl From<&AppError> for StatusError {
    fn from(error: &AppError) -> Self {
        Self {
            kind: error.kind(),
            message: error.to_string(),
        }
    }
}

/// Where the launcher's update stands. Times are milliseconds since the Unix epoch.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "state", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum UpdateStatus {
    /// Not checked yet since the start.
    Idle,
    Checking,
    UpToDate {
        checked_at: u64,
    },
    Downloading {
        version: String,
        received: u64,
        total: Option<u64>,
    },
    /// Downloaded and verified: it installs on request, or when the launcher quits.
    Ready {
        version: String,
        notes: Option<String>,
        date: Option<i64>,
    },
    Failed {
        error: StatusError,
        checked_at: u64,
    },
}

/// The update downloaded and waiting to be installed, with its bytes.
struct Downloaded {
    update: Update,
    bytes: Vec<u8>,
}

/// The updater's state, managed by Tauri.
pub struct UpdateService {
    status: Mutex<UpdateStatus>,
    downloaded: Mutex<Option<Downloaded>>,
    busy: AtomicBool,
}

impl Default for UpdateService {
    fn default() -> Self {
        Self {
            status: Mutex::new(UpdateStatus::Idle),
            downloaded: Mutex::new(None),
            busy: AtomicBool::new(false),
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// What a failure of the updater plugin means for the user.
#[must_use]
pub fn explain(error: &tauri_plugin_updater::Error) -> AppError {
    use tauri_plugin_updater::Error as E;
    match error {
        E::Reqwest(e) if e.is_connect() || e.is_timeout() => {
            AppError::Offline("The launcher could not look for updates: you seem to be offline.".into())
        }
        E::Minisign(_) | E::Base64(_) | E::SignatureUtf8(_) => AppError::Checksum(
            "The update's signature does not match the launcher's key, so it was not installed.".into(),
        ),
        E::Reqwest(_) | E::Network(_) | E::Http(_) => {
            AppError::Http(format!("The update server answered something unexpected: {error}."))
        }
        _ => AppError::Internal(format!("The update failed: {error}.")),
    }
}

/// Whether a failed check only means that no release is published yet: then there is simply nothing to install.
#[must_use]
pub fn nothing_published(error: &tauri_plugin_updater::Error) -> bool {
    matches!(error, tauri_plugin_updater::Error::ReleaseNotFound)
}

impl UpdateService {
    /// The current status.
    #[must_use]
    pub fn status(&self) -> UpdateStatus {
        self.status.lock().map_or(UpdateStatus::Idle, |s| s.clone())
    }

    fn set<R: Runtime>(&self, app: &AppHandle<R>, status: UpdateStatus) {
        if let Ok(mut current) = self.status.lock() {
            if *current == status {
                return;
            }
            current.clone_from(&status);
        }
        if let Err(e) = app.emit(UPDATE_STATUS, &status) {
            tracing::warn!("{UPDATE_STATUS} could not be emitted: {e}");
        }
    }

    /// Looks for an update and downloads it. Does nothing while another check runs, or once an update is ready.
    pub async fn check<R: Runtime>(&self, app: &AppHandle<R>) -> UpdateStatus {
        if matches!(self.status(), UpdateStatus::Ready { .. }) || self.busy.swap(true, Ordering::SeqCst) {
            return self.status();
        }
        self.set(app, UpdateStatus::Checking);
        let status = match self.check_and_download(app).await {
            Ok(status) => status,
            Err(error) => {
                tracing::warn!(kind = error.kind(), "update check failed: {error}");
                UpdateStatus::Failed {
                    error: StatusError::from(&error),
                    checked_at: now_ms(),
                }
            }
        };
        self.set(app, status.clone());
        self.busy.store(false, Ordering::SeqCst);
        status
    }

    async fn check_and_download<R: Runtime>(&self, app: &AppHandle<R>) -> Result<UpdateStatus, AppError> {
        let updater = app.updater().map_err(|e| explain(&e))?;
        let update = match updater.check().await {
            Ok(Some(update)) => update,
            Ok(None) => return Ok(UpdateStatus::UpToDate { checked_at: now_ms() }),
            Err(e) if nothing_published(&e) => {
                tracing::info!("no launcher release is published yet");
                return Ok(UpdateStatus::UpToDate { checked_at: now_ms() });
            }
            Err(e) => return Err(explain(&e)),
        };
        tracing::info!(version = update.version, "a launcher update is available");
        let version = update.version.clone();
        let mut received: u64 = 0;
        // The plugin checks the signature against the public key before handing the bytes over.
        let bytes = update
            .download(
                |chunk, total| {
                    received += chunk as u64;
                    self.set(
                        app,
                        UpdateStatus::Downloading {
                            version: version.clone(),
                            received,
                            total,
                        },
                    );
                },
                || {},
            )
            .await
            .map_err(|e| explain(&e))?;
        let ready = UpdateStatus::Ready {
            version: update.version.clone(),
            notes: update.body.clone().filter(|n| !n.trim().is_empty()),
            date: update.date.map(|d| d.unix_timestamp() * 1000),
        };
        if let Ok(mut downloaded) = self.downloaded.lock() {
            *downloaded = Some(Downloaded { update, bytes });
        }
        tracing::info!(version, "launcher update downloaded");
        Ok(ready)
    }

    /// Installs the downloaded update. The caller restarts the launcher after.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] when no update is ready, then the errors of the install.
    pub fn install(&self) -> Result<String, AppError> {
        let downloaded = self
            .downloaded
            .lock()
            .map_err(|_| AppError::Internal("The update is unavailable after an earlier failure.".into()))?
            .take()
            .ok_or_else(|| AppError::NotFound("No update is ready to install.".into()))?;
        let version = downloaded.update.version.clone();
        if let Err(e) = downloaded.update.install(&downloaded.bytes) {
            // Keep it: the user may retry, or it installs on quit.
            let error = explain(&e);
            if let Ok(mut slot) = self.downloaded.lock() {
                *slot = Some(downloaded);
            }
            return Err(error);
        }
        tracing::info!(version, "launcher update installed");
        Ok(version)
    }

    fn is_ready(&self) -> bool {
        self.downloaded.lock().is_ok_and(|d| d.is_some())
    }
}

/// Whether the launcher looks for updates on its own: release builds only, so development never hits the server.
#[must_use]
pub fn checks_on_its_own() -> bool {
    !cfg!(debug_assertions)
}

/// Checks at start, then every [`CHECK_EVERY`].
pub fn start<R: Runtime>(app: &AppHandle<R>) {
    if !checks_on_its_own() {
        tracing::info!("development build: the launcher does not look for updates on its own");
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            app.state::<UpdateService>().check(&app).await;
            tokio::time::sleep(CHECK_EVERY).await;
        }
    });
}

/// When the launcher quits with an update ready and the setting on, installs it.
pub fn install_on_quit<R: Runtime>(app: &AppHandle<R>) {
    let service = app.state::<UpdateService>();
    let wanted = app
        .state::<SettingsStore>()
        .get()
        .is_ok_and(|s| s.install_updates_on_quit);
    if !wanted || !service.is_ready() {
        return;
    }
    if let Err(e) = service.install() {
        tracing::warn!("the update could not be installed on quit: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_status_reaches_the_frontend_in_camel_case() {
        let ready = UpdateStatus::Ready {
            version: "0.2.0".into(),
            notes: Some("Faster installs.".into()),
            date: Some(1_765_000_000_000),
        };
        assert_eq!(
            serde_json::to_value(ready).unwrap(),
            serde_json::json!({
                "state": "ready", "version": "0.2.0", "notes": "Faster installs.", "date": 1_765_000_000_000_i64
            })
        );
        let downloading = UpdateStatus::Downloading {
            version: "0.2.0".into(),
            received: 10,
            total: None,
        };
        assert_eq!(
            serde_json::to_value(downloading).unwrap(),
            serde_json::json!({ "state": "downloading", "version": "0.2.0", "received": 10, "total": null })
        );
        assert_eq!(
            serde_json::to_value(UpdateStatus::UpToDate { checked_at: 5 }).unwrap(),
            serde_json::json!({ "state": "upToDate", "checkedAt": 5 })
        );
    }

    #[test]
    fn a_failure_carries_its_kind_and_message() {
        let failed = UpdateStatus::Failed {
            error: StatusError::from(&AppError::Offline("No connection.".into())),
            checked_at: 1,
        };
        assert_eq!(
            serde_json::to_value(failed).unwrap(),
            serde_json::json!({
                "state": "failed", "error": { "kind": "offline", "message": "No connection." }, "checkedAt": 1
            })
        );
    }

    #[test]
    fn explains_the_plugin_errors() {
        use tauri_plugin_updater::Error as E;
        assert_eq!(explain(&E::SignatureUtf8("x".into())).kind(), "checksum");
        assert_eq!(explain(&E::Network("502".into())).kind(), "http");
        assert_eq!(explain(&E::UnsupportedOs).kind(), "internal");
        assert!(nothing_published(&E::ReleaseNotFound));
        assert!(!nothing_published(&E::UnsupportedOs));
    }

    #[test]
    fn installing_without_an_update_ready_is_refused() {
        let service = UpdateService::default();
        assert_eq!(service.install().unwrap_err().kind(), "not_found");
        assert!(!service.is_ready());
        assert_eq!(service.status(), UpdateStatus::Idle);
    }

    #[test]
    fn development_builds_do_not_check_on_their_own() {
        assert_eq!(checks_on_its_own(), !cfg!(debug_assertions));
    }
}
