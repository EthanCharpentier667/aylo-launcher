//! Where the launcher keeps its files. Every path is built with `std::path`, never by joining strings.

use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{AppHandle, Manager, Runtime};

use crate::AppError;

use super::Settings;

/// The folders of the launcher, before the settings override any of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    /// Holds `settings.json`.
    pub config_dir: PathBuf,
    /// Holds `engines/`, `cache/` and `logs/`.
    pub data_dir: PathBuf,
    /// Where new projects go by default: `<Documents>/AYLO Projects`.
    pub default_projects_dir: PathBuf,
}

impl AppPaths {
    /// The platform's folders for this app (`dev.aylo.launcher`).
    ///
    /// # Errors
    ///
    /// When the OS gives no config or data folder.
    pub fn resolve<R: Runtime>(app: &AppHandle<R>) -> Result<Self, AppError> {
        let path = app.path();
        let unknown = |what: &str, e: tauri::Error| AppError::Internal(format!("No {what} folder: {e}."));
        let config_dir = path.app_config_dir().map_err(|e| unknown("config", e))?;
        let data_dir = path.app_data_dir().map_err(|e| unknown("data", e))?;
        let documents = path
            .document_dir()
            .or_else(|_| path.home_dir())
            .map_err(|e| unknown("documents", e))?;
        Ok(Self {
            config_dir,
            data_dir,
            default_projects_dir: documents.join("AYLO Projects"),
        })
    }

    #[must_use]
    pub fn settings_file(&self) -> PathBuf {
        self.config_dir.join("settings.json")
    }

    #[must_use]
    pub fn default_engines_dir(&self) -> PathBuf {
        self.data_dir.join("engines")
    }

    #[must_use]
    pub fn cache_dir(&self) -> PathBuf {
        self.data_dir.join("cache")
    }

    #[must_use]
    pub fn logs_dir(&self) -> PathBuf {
        self.data_dir.join("logs")
    }

    /// The folders in use once the settings are applied.
    #[must_use]
    pub fn effective(&self, settings: &Settings) -> ResolvedPaths {
        ResolvedPaths {
            engines_dir: settings
                .engines_dir
                .clone()
                .unwrap_or_else(|| self.default_engines_dir()),
            projects_dir: settings
                .projects_dir
                .clone()
                .unwrap_or_else(|| self.default_projects_dir.clone()),
            cache_dir: self.cache_dir(),
            logs_dir: self.logs_dir(),
            config_dir: self.config_dir.clone(),
        }
    }
}

/// The folders in use, as the frontend shows them.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedPaths {
    pub engines_dir: PathBuf,
    pub projects_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub logs_dir: PathBuf,
    pub config_dir: PathBuf,
}

impl ResolvedPaths {
    #[must_use]
    pub fn engines(&self) -> &Path {
        &self.engines_dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths() -> AppPaths {
        let root = std::env::temp_dir().join("aylo-paths-test");
        AppPaths {
            config_dir: root.join("config"),
            data_dir: root.join("data"),
            default_projects_dir: root.join("docs").join("AYLO Projects"),
        }
    }

    #[test]
    fn defaults_live_in_the_data_folder() {
        let paths = paths();
        let resolved = paths.effective(&Settings::default());
        assert_eq!(resolved.engines_dir, paths.data_dir.join("engines"));
        assert_eq!(resolved.logs_dir, paths.data_dir.join("logs"));
        assert_eq!(resolved.cache_dir, paths.data_dir.join("cache"));
        assert_eq!(resolved.projects_dir, paths.default_projects_dir);
        assert_eq!(paths.settings_file(), paths.config_dir.join("settings.json"));
    }

    #[test]
    fn settings_override_the_engines_and_projects_folders() {
        let paths = paths();
        let custom = std::env::temp_dir().join("custom");
        let settings = Settings {
            engines_dir: Some(custom.join("e")),
            projects_dir: Some(custom.join("p")),
            ..Settings::default()
        };
        let resolved = paths.effective(&settings);
        assert_eq!(resolved.engines(), custom.join("e"));
        assert_eq!(resolved.projects_dir, custom.join("p"));
    }
}
