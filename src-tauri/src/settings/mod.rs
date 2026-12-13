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

fn poisoned() -> AppError {
    AppError::Internal("The settings are unavailable after an earlier failure. Restart the launcher.".into())
}

