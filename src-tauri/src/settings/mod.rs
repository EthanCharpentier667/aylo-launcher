//! Settings and app paths (LCH-05). The settings are JSON in the app config folder, owned by the Rust side (D3):
//! versioned, written atomically, and replaced by the defaults if the file is corrupt.

pub mod paths;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::AppError;
use crate::fsx::{ensure_writable_dir, write_atomic};

/// The version `Settings` are saved with. Raise it, and add a step to [`migrate`], when the shape changes.
pub const SETTINGS_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
    System,
}

/// The screens the launcher reopens on.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Screen {
    #[default]
    Projects,
    Installs,
    Learn,
    Settings,
}

/// How the projects are shown.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ProjectsView {
    #[default]
    Grid,
    List,
}

/// How the projects are sorted: the most recently opened first, or by name.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ProjectsSort {
    #[default]
    Recent,
    Name,
}

/// The engine channels shown besides Stable (D6). While the engine has no stable release, the catalog shows Preview
/// whatever this says.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct Channels {
    pub preview: bool,
    pub nightly: bool,
}

/// What the user chose. A missing field takes its default, so an older file still loads.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub version: u32,
    pub theme: Theme,
    /// Where new projects go; `None` is `<Documents>/AYLO Projects`.
    pub projects_dir: Option<PathBuf>,
    /// Where engines are installed; `None` is `<app data>/engines`.
    pub engines_dir: Option<PathBuf>,
    pub channels: Channels,
    pub last_screen: Screen,
    pub first_run_done: bool,
    /// The engine version new projects use; `None` until one is installed and chosen.
    pub default_engine: Option<String>,
    pub projects_view: ProjectsView,
    pub projects_sort: ProjectsSort,
    /// Installs a downloaded launcher update when the launcher quits.
    pub install_updates_on_quit: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            theme: Theme::Dark,
            projects_dir: None,
            engines_dir: None,
            channels: Channels::default(),
            last_screen: Screen::Projects,
            first_run_done: false,
            default_engine: None,
            projects_view: ProjectsView::Grid,
            projects_sort: ProjectsSort::Recent,
            install_updates_on_quit: true,
        }
    }
}

/// A partial update: only the fields that are present change. A folder set to `null` goes back to its default.
#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct SettingsPatch {
    pub theme: Option<Theme>,
    #[serde(deserialize_with = "present")]
    pub projects_dir: Option<Option<PathBuf>>,
    #[serde(deserialize_with = "present")]
    pub engines_dir: Option<Option<PathBuf>>,
    pub channels: Option<Channels>,
    pub last_screen: Option<Screen>,
    pub first_run_done: Option<bool>,
    pub projects_view: Option<ProjectsView>,
    pub projects_sort: Option<ProjectsSort>,
    pub install_updates_on_quit: Option<bool>,
}

/// Tells a field set to `null` (`Some(None)`) from a missing one (`None`).
#[allow(
    clippy::option_option,
    reason = "missing, null and a value are three different updates"
)]
fn present<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

impl Settings {
    /// Applies `patch`, checking that the folders it sets can be written to.
    ///
    /// # Errors
    ///
    /// [`AppError::InvalidInput`] when a folder is relative, a file, or not writable. Nothing changes then.
    pub fn apply(&self, patch: SettingsPatch) -> Result<Self, AppError> {
        let mut next = self.clone();
        if let Some(Some(dir)) = &patch.projects_dir {
            ensure_writable_dir(dir)?;
        }
        if let Some(Some(dir)) = &patch.engines_dir {
            ensure_writable_dir(dir)?;
        }
        if let Some(theme) = patch.theme {
            next.theme = theme;
        }
        if let Some(dir) = patch.projects_dir {
            next.projects_dir = dir;
        }
        if let Some(dir) = patch.engines_dir {
            next.engines_dir = dir;
        }
        if let Some(channels) = patch.channels {
            next.channels = channels;
        }
        if let Some(screen) = patch.last_screen {
            next.last_screen = screen;
        }
        if let Some(done) = patch.first_run_done {
            next.first_run_done = done;
        }
        if let Some(view) = patch.projects_view {
            next.projects_view = view;
        }
        if let Some(sort) = patch.projects_sort {
            next.projects_sort = sort;
        }
        if let Some(on) = patch.install_updates_on_quit {
            next.install_updates_on_quit = on;
        }
        Ok(next)
    }
}

/// Brings a saved file up to [`SETTINGS_VERSION`].
///
/// - **0**, files without a `version` (written before settings were versioned): the same fields, so only the
///   version is set.
fn migrate(mut value: Value) -> Value {
    let version = value.get("version").and_then(Value::as_u64).unwrap_or(0);
    if version < 1
        && let Some(object) = value.as_object_mut()
    {
        object.insert("version".into(), Value::from(1));
    }
    value
}

/// What [`load`] found.
#[derive(Debug, PartialEq, Eq)]
pub enum Loaded {
    /// The file was read (and migrated if it was older).
    Read(Settings),
    /// There was no file yet: the defaults.
    Fresh(Settings),
    /// The file could not be read; it was moved to `moved_to` and the defaults are used.
    Recovered {
        settings: Settings,
        moved_to: PathBuf,
        reason: String,
    },
}

impl Loaded {
    #[must_use]
    pub fn settings(&self) -> &Settings {
        match self {
            Self::Read(s) | Self::Fresh(s) | Self::Recovered { settings: s, .. } => s,
        }
    }
}

/// Reads the settings at `path`. A corrupt file is moved aside (`settings.json.corrupt-<time>`) and the defaults
/// are returned, so the launcher always starts.
///
/// # Errors
///
/// Only when the file exists, cannot be read and cannot be moved aside.
pub fn load(path: &Path) -> Result<Loaded, AppError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Loaded::Fresh(Settings::default())),
        Err(e) => return recover(path, &e.to_string()),
    };
    let parsed = serde_json::from_str::<Value>(&text)
        .map_err(|e| e.to_string())
        .and_then(|value| {
            if value.is_object() {
                Ok(value)
            } else {
                Err("the file does not hold a JSON object".into())
            }
        })
        .map(migrate)
        .and_then(|value| serde_json::from_value::<Settings>(value).map_err(|e| e.to_string()));
    match parsed {
        Ok(mut settings) => {
            settings.version = SETTINGS_VERSION;
            Ok(Loaded::Read(settings))
        }
        Err(reason) => recover(path, &reason),
    }
}

fn recover(path: &Path, reason: &str) -> Result<Loaded, AppError> {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".corrupt-{stamp}"));
    let moved_to = path.with_file_name(name);
    fs::rename(path, &moved_to)?;
    Ok(Loaded::Recovered {
        settings: Settings::default(),
        moved_to,
        reason: reason.to_owned(),
    })
}

/// Saves `settings` at `path`, atomically.
///
/// # Errors
///
/// When the config folder cannot be written to.
pub fn save(path: &Path, settings: &Settings) -> Result<(), AppError> {
    let mut json = serde_json::to_vec_pretty(settings).map_err(|e| AppError::Internal(e.to_string()))?;
    json.push(b'\n');
    write_atomic(path, &json)
}

/// The settings in memory, and the file they are saved to. Managed as Tauri state.
#[derive(Debug)]
pub struct SettingsStore {
    path: PathBuf,
    current: Mutex<Settings>,
}

impl SettingsStore {
    #[must_use]
    pub fn new(path: PathBuf, settings: Settings) -> Self {
        Self {
            path,
            current: Mutex::new(settings),
        }
    }

    /// A copy of the current settings.
    ///
    /// # Errors
    ///
    /// When another thread panicked while holding the settings.
    pub fn get(&self) -> Result<Settings, AppError> {
        self.current.lock().map(|s| s.clone()).map_err(|_| poisoned())
    }

    /// Applies `patch`, saves, and returns the new settings. Nothing changes if it is invalid or cannot be saved.
    ///
    /// # Errors
    ///
    /// [`AppError::InvalidInput`] for an invalid patch, [`AppError::Io`] when saving fails.
    pub fn update(&self, patch: SettingsPatch) -> Result<Settings, AppError> {
        let mut current = self.current.lock().map_err(|_| poisoned())?;
        let next = current.apply(patch)?;
        save(&self.path, &next)?;
        *current = next.clone();
        Ok(next)
    }
}

impl SettingsStore {
    /// What `patch` would give, checked but neither saved nor applied.
    ///
    /// # Errors
    ///
    /// [`AppError::InvalidInput`] for an invalid patch.
    pub fn preview(&self, patch: SettingsPatch) -> Result<Settings, AppError> {
        self.current.lock().map_err(|_| poisoned())?.apply(patch)
    }

    /// Replaces every setting, and saves.
    ///
    /// # Errors
    ///
    /// [`AppError::Io`] when saving fails; nothing changes then.
    pub fn replace(&self, settings: Settings) -> Result<Settings, AppError> {
        let mut current = self.current.lock().map_err(|_| poisoned())?;
        save(&self.path, &settings)?;
        *current = settings.clone();
        Ok(settings)
    }

    /// Sets or clears the default engine, and saves.
    ///
    /// # Errors
    ///
    /// [`AppError::Io`] when saving fails; nothing changes then.
    pub fn set_default_engine(&self, version: Option<String>) -> Result<Settings, AppError> {
        let mut current = self.current.lock().map_err(|_| poisoned())?;
        let next = Settings {
            default_engine: version,
            ..current.clone()
        };
        save(&self.path, &next)?;
        *current = next.clone();
        Ok(next)
    }
}

fn poisoned() -> AppError {
    AppError::Internal("The settings are unavailable after an earlier failure. Restart the launcher.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(dir: &tempfile::TempDir) -> PathBuf {
        dir.path().join("settings.json")
    }

    #[test]
    fn defaults() {
        let s = Settings::default();
        assert_eq!(s.version, SETTINGS_VERSION);
        assert_eq!(s.theme, Theme::Dark);
        assert_eq!(s.last_screen, Screen::Projects);
        assert_eq!(
            s.channels,
            Channels {
                preview: false,
                nightly: false
            }
        );
        assert!(s.projects_dir.is_none() && s.engines_dir.is_none() && !s.first_run_done);
    }

    #[test]
    fn a_missing_file_gives_the_defaults() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(load(&file(&dir)).unwrap(), Loaded::Fresh(Settings::default()));
    }

    #[test]
    fn round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings {
            theme: Theme::System,
            projects_dir: Some(dir.path().join("games")),
            channels: Channels {
                preview: true,
                nightly: true,
            },
            last_screen: Screen::Installs,
            first_run_done: true,
            ..Settings::default()
        };
        save(&file(&dir), &settings).unwrap();
        assert_eq!(load(&file(&dir)).unwrap(), Loaded::Read(settings));
    }

    #[test]
    fn saves_camel_case_json() {
        let dir = tempfile::tempdir().unwrap();
        save(&file(&dir), &Settings::default()).unwrap();
        let json: Value = serde_json::from_str(&fs::read_to_string(file(&dir)).unwrap()).unwrap();
        assert_eq!(json["version"], 1);
        assert_eq!(json["lastScreen"], "projects");
        assert_eq!(json["firstRunDone"], false);
        assert_eq!(json["channels"]["nightly"], false);
    }

    #[test]
    fn migrates_a_file_without_a_version() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(file(&dir), r#"{ "theme": "light", "lastScreen": "learn" }"#).unwrap();
        let Loaded::Read(settings) = load(&file(&dir)).unwrap() else {
            panic!("expected the file to be read")
        };
        assert_eq!(settings.version, SETTINGS_VERSION);
        assert_eq!(settings.theme, Theme::Light);
        assert_eq!(settings.last_screen, Screen::Learn);
        assert!(!settings.first_run_done, "a field the old file lacks takes its default");
    }

    #[test]
    fn keeps_known_fields_of_a_newer_file() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(file(&dir), r#"{ "version": 9, "theme": "light", "somethingNew": 1 }"#).unwrap();
        let loaded = load(&file(&dir)).unwrap();
        assert_eq!(loaded.settings().theme, Theme::Light);
    }

    #[test]
    fn a_corrupt_file_is_moved_aside_and_replaced_by_the_defaults() {
        for content in ["{ not json", "[1, 2]", r#"{ "theme": "purple" }"#] {
            let dir = tempfile::tempdir().unwrap();
            fs::write(file(&dir), content).unwrap();

            let Loaded::Recovered { settings, moved_to, .. } = load(&file(&dir)).unwrap() else {
                panic!("expected a recovery for {content}")
            };

            assert_eq!(settings, Settings::default());
            assert!(!file(&dir).exists());
            assert_eq!(fs::read_to_string(&moved_to).unwrap(), content);
            assert!(
                moved_to
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("settings.json.corrupt-")
            );
        }
    }

    #[test]
    fn a_patch_changes_only_its_fields() {
        let patch: SettingsPatch = serde_json::from_str(r#"{ "theme": "light", "lastScreen": "settings" }"#).unwrap();
        let next = Settings::default().apply(patch).unwrap();
        assert_eq!(
            next,
            Settings {
                theme: Theme::Light,
                last_screen: Screen::Settings,
                ..Settings::default()
            }
        );
    }

    #[test]
    fn remembers_the_projects_view_and_sort() {
        assert_eq!(Settings::default().projects_view, ProjectsView::Grid);
        assert_eq!(Settings::default().projects_sort, ProjectsSort::Recent);
        let patch: SettingsPatch =
            serde_json::from_str(r#"{ "projectsView": "list", "projectsSort": "name" }"#).unwrap();
        let next = Settings::default().apply(patch).unwrap();
        assert_eq!(
            (next.projects_view, next.projects_sort),
            (ProjectsView::List, ProjectsSort::Name)
        );
        let older: Settings = serde_json::from_str(r#"{ "version": 1, "theme": "light" }"#).unwrap();
        assert_eq!(older.projects_view, ProjectsView::Grid);
    }

    #[test]
    fn a_folder_set_to_null_goes_back_to_its_default() {
        let dir = tempfile::tempdir().unwrap();
        let start = Settings {
            engines_dir: Some(dir.path().to_path_buf()),
            ..Settings::default()
        };
        let patch: SettingsPatch = serde_json::from_str(r#"{ "enginesDir": null }"#).unwrap();
        assert_eq!(start.apply(patch).unwrap().engines_dir, None);
        let untouched: SettingsPatch = serde_json::from_str("{}").unwrap();
        assert_eq!(start.apply(untouched).unwrap().engines_dir, start.engines_dir);
    }

    #[test]
    fn an_invalid_folder_is_refused_and_nothing_changes() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(file(&dir), Settings::default());
        let a_file = dir.path().join("a-file");
        fs::write(&a_file, "x").unwrap();

        for bad in [PathBuf::from("relative/games"), a_file] {
            let patch = SettingsPatch {
                projects_dir: Some(Some(bad)),
                ..SettingsPatch::default()
            };
            assert!(matches!(store.update(patch), Err(AppError::InvalidInput(_))));
        }
        assert_eq!(store.get().unwrap(), Settings::default());
        assert!(!file(&dir).exists(), "nothing was saved");
    }

    #[test]
    fn unknown_patch_fields_are_refused() {
        assert!(serde_json::from_str::<SettingsPatch>(r#"{ "colour": "red" }"#).is_err());
    }

    #[test]
    fn the_store_saves_each_update_and_survives_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(file(&dir), Settings::default());
        let games = dir.path().join("games");

        store
            .update(SettingsPatch {
                projects_dir: Some(Some(games.clone())),
                first_run_done: Some(true),
                ..SettingsPatch::default()
            })
            .unwrap();

        let reloaded = load(&file(&dir)).unwrap();
        assert_eq!(reloaded.settings().projects_dir, Some(games));
        assert!(reloaded.settings().first_run_done);
    }

    #[test]
    fn installs_updates_on_quit_unless_told_not_to() {
        assert!(Settings::default().install_updates_on_quit);
        let dir = tempfile::tempdir().unwrap();
        fs::write(file(&dir), r#"{ "version": 1, "theme": "dark" }"#).unwrap();
        assert!(
            load(&file(&dir)).unwrap().settings().install_updates_on_quit,
            "a file from before the setting keeps updates on"
        );
        let off = Settings::default()
            .apply(SettingsPatch {
                install_updates_on_quit: Some(false),
                ..SettingsPatch::default()
            })
            .unwrap();
        assert!(!off.install_updates_on_quit);
    }

    #[test]
    fn previews_a_patch_without_saving_it() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(file(&dir), Settings::default());
        let engines = dir.path().join("engines");
        fs::create_dir_all(&engines).unwrap();
        let patch = SettingsPatch {
            engines_dir: Some(Some(engines.clone())),
            ..SettingsPatch::default()
        };

        assert_eq!(store.preview(patch).unwrap().engines_dir, Some(engines));
        assert_eq!(store.get().unwrap().engines_dir, None);
        assert!(!file(&dir).exists(), "a preview saves nothing");
        let relative = SettingsPatch {
            engines_dir: Some(Some(PathBuf::from("engines"))),
            ..SettingsPatch::default()
        };
        assert_eq!(store.preview(relative).unwrap_err().kind(), "invalid_input");
    }

    #[test]
    fn replaces_every_setting() {
        let dir = tempfile::tempdir().unwrap();
        let used = Settings {
            first_run_done: true,
            theme: Theme::Light,
            ..Settings::default()
        };
        let store = SettingsStore::new(file(&dir), used);

        store.replace(Settings::default()).unwrap();

        assert_eq!(store.get().unwrap(), Settings::default());
        assert_eq!(load(&file(&dir)).unwrap(), Loaded::Read(Settings::default()));
    }
}
