//! The list of projects, their engine version, and creating one from a template (LCH-08, LCH-09).
//!
//! The list lives in the launcher's data (`projects.json`), never in a game folder (D8). A game folder is any folder
//! with a `project.luau`; that file is never parsed (the engine contract).

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::AppError;
use crate::fsx::write_atomic;
use crate::install::check_version;

/// The file in the app data that holds the list.
pub const PROJECTS_FILE: &str = "projects.json";
/// The one file a game folder must contain.
pub const PROJECT_FILE: &str = "project.luau";
/// The version of the format of `projects.json`.
pub const PROJECTS_VERSION: u32 = 1;

/// A project the launcher knows. Times are milliseconds since the Unix epoch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub path: PathBuf,
    /// The folder name.
    pub name: String,
    /// The engine version it opens with; `None` until one is chosen.
    pub engine: Option<String>,
    pub added_at: u64,
    pub last_opened_at: Option<u64>,
    pub pinned: bool,
}

/// Whether a project can be opened as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Ok,
    /// Its folder, or its `project.luau`, is gone: it can be located again or removed from the list.
    MissingFolder,
    /// Its engine version is not installed, or it has none.
    MissingEngine,
}

/// A project with its status, as `list_projects` returns it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectEntry {
    #[serde(flatten)]
    pub project: Project,
    pub status: ProjectStatus,
}

#[derive(Debug, Serialize, Deserialize)]
struct ProjectsFile {
    version: u32,
    projects: Vec<Project>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// The display name of a game folder: its last component.
#[must_use]
pub fn folder_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Whether `path` is a folder that holds a `project.luau` file.
#[must_use]
pub fn is_game_folder(path: &Path) -> bool {
    path.join(PROJECT_FILE).is_file()
}

/// Checks that `path` is a game folder the launcher can add.
///
/// # Errors
///
/// [`AppError::InvalidInput`] for a relative path, a file, or a folder without `project.luau`;
/// [`AppError::NotFound`] when the folder does not exist.
pub fn check_game_folder(path: &Path) -> Result<(), AppError> {
    if !path.is_absolute() {
        return Err(AppError::InvalidInput(format!(
            "{} is not a full path.",
            path.display()
        )));
    }
    if !path.exists() {
        return Err(AppError::NotFound(format!("{} does not exist.", path.display())));
    }
    if !path.is_dir() {
        return Err(AppError::InvalidInput(format!(
            "{} is a file. Choose the game's folder.",
            path.display()
        )));
    }
    if !is_game_folder(path) {
        return Err(AppError::InvalidInput(format!(
            "{} is not an AYLO game: it has no {PROJECT_FILE}. Choose the folder that contains it.",
            path.display()
        )));
    }
    Ok(())
}

/// Whether two paths name the same folder: compared once resolved when both exist, as written otherwise.
fn same_folder(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Reads the list at `path`. A missing file is an empty list; a corrupt one is moved aside
/// (`projects.json.corrupt-<time>`) so the launcher still starts, and the reason is returned with the empty list.
///
/// # Errors
///
/// Only when the file exists, cannot be read and cannot be moved aside.
pub fn load(path: &Path) -> Result<(Vec<Project>, Option<String>), AppError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((Vec::new(), None)),
        Err(e) => return recover(path, &e.to_string()),
    };
    match serde_json::from_str::<ProjectsFile>(&text) {
        Ok(file) if file.version <= PROJECTS_VERSION => Ok((file.projects, None)),
        Ok(file) => recover(
            path,
            &format!("the file has version {}, newer than this launcher", file.version),
        ),
        Err(e) => recover(path, &e.to_string()),
    }
}

fn recover(path: &Path, reason: &str) -> Result<(Vec<Project>, Option<String>), AppError> {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".corrupt-{}", now_ms() / 1000));
    let moved_to = path.with_file_name(name);
    fs::rename(path, &moved_to)?;
    Ok((
        Vec::new(),
        Some(format!(
            "The project list could not be read ({reason}); it was moved to {}.",
            moved_to.display()
        )),
    ))
}

/// Saves the list at `path`, atomically.
///
/// # Errors
///
/// When the data folder cannot be written to.
pub fn save(path: &Path, projects: &[Project]) -> Result<(), AppError> {
    let file = ProjectsFile {
        version: PROJECTS_VERSION,
        projects: projects.to_vec(),
    };
    let mut json = serde_json::to_vec_pretty(&file).map_err(|e| AppError::Internal(e.to_string()))?;
    json.push(b'\n');
    write_atomic(path, &json)
}

/// The list in memory, and the file it is saved to. Managed as Tauri state. Every change is saved before it is
/// kept: a change that cannot be saved changes nothing.
#[derive(Debug)]
pub struct ProjectStore {
    path: PathBuf,
    projects: Mutex<Vec<Project>>,
}

impl ProjectStore {
    #[must_use]
    pub fn new(path: PathBuf, projects: Vec<Project>) -> Self {
        Self {
            path,
            projects: Mutex::new(projects),
        }
    }

    /// The projects with their status, pinned first, then the most recently opened (or added) first.
    ///
    /// # Errors
    ///
    /// When another thread panicked while holding the list.
    pub fn list(&self, installed: &HashSet<String>) -> Result<Vec<ProjectEntry>, AppError> {
        let projects = self.projects.lock().map_err(|_| poisoned())?.clone();
        let mut entries: Vec<ProjectEntry> = projects
            .into_iter()
            .map(|project| {
                let status = if !is_game_folder(&project.path) {
                    ProjectStatus::MissingFolder
                } else if project.engine.as_ref().is_none_or(|v| !installed.contains(v)) {
                    ProjectStatus::MissingEngine
                } else {
                    ProjectStatus::Ok
                };
                ProjectEntry { project, status }
            })
            .collect();
        entries.sort_by_key(|e| {
            (
                std::cmp::Reverse(e.project.pinned),
                std::cmp::Reverse(e.project.last_opened_at.unwrap_or(e.project.added_at)),
            )
        });
        Ok(entries)
    }

    /// Adds the game folder at `path` with `engine`. Adding a folder already in the list returns that project,
    /// unchanged.
    ///
    /// # Errors
    ///
    /// Those of [`check_game_folder`], and [`AppError::Io`] when the list cannot be saved.
    pub fn add(&self, path: &Path, engine: Option<String>) -> Result<Project, AppError> {
        check_game_folder(path)?;
        let mut projects = self.projects.lock().map_err(|_| poisoned())?;
        if let Some(existing) = projects.iter().find(|p| same_folder(&p.path, path)) {
            return Ok(existing.clone());
        }
        let added_at = now_ms();
        let project = Project {
            id: new_id(&projects, added_at),
            path: path.to_path_buf(),
            name: folder_name(path),
            engine,
            added_at,
            last_opened_at: None,
            pinned: false,
        };
        let mut next = projects.clone();
        next.push(project.clone());
        save(&self.path, &next)?;
        *projects = next;
        Ok(project)
    }

    /// Forgets a project. Its folder and files are never touched.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] for an unknown id, [`AppError::Io`] when the list cannot be saved.
    pub fn remove(&self, id: &str) -> Result<(), AppError> {
        let mut projects = self.projects.lock().map_err(|_| poisoned())?;
        let next: Vec<Project> = projects.iter().filter(|p| p.id != id).cloned().collect();
        if next.len() == projects.len() {
            return Err(not_found());
        }
        save(&self.path, &next)?;
        *projects = next;
        Ok(())
    }

    /// Points a project at its folder's new place; its name follows the new folder.
    ///
    /// # Errors
    ///
    /// Those of [`check_game_folder`]; [`AppError::Conflict`] when another project already uses that folder;
    /// [`AppError::NotFound`] for an unknown id.
    pub fn relocate(&self, id: &str, path: &Path) -> Result<Project, AppError> {
        check_game_folder(path)?;
        let mut projects = self.projects.lock().map_err(|_| poisoned())?;
        if let Some(other) = projects.iter().find(|p| p.id != id && same_folder(&p.path, path)) {
            return Err(AppError::Conflict(format!(
                "{} is already in the list as {}.",
                path.display(),
                other.name
            )));
        }
        self.change(&mut projects, id, |p| {
            p.path = path.to_path_buf();
            p.name = folder_name(path);
        })
    }

    /// Sets the engine version a project opens with. It need not be installed yet.
    ///
    /// # Errors
    ///
    /// [`AppError::InvalidInput`] for a version that is not SemVer; [`AppError::NotFound`] for an unknown id.
    pub fn set_engine(&self, id: &str, version: &str) -> Result<Project, AppError> {
        check_version(version)?;
        let mut projects = self.projects.lock().map_err(|_| poisoned())?;
        self.change(&mut projects, id, |p| p.engine = Some(version.to_owned()))
    }

    /// Records that a project was just opened.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] for an unknown id, [`AppError::Io`] when the list cannot be saved.
    pub fn touch(&self, id: &str) -> Result<Project, AppError> {
        let mut projects = self.projects.lock().map_err(|_| poisoned())?;
        let at = now_ms();
        self.change(&mut projects, id, |p| p.last_opened_at = Some(at))
    }

    /// Pins a project to the top of the list, or unpins it.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] for an unknown id, [`AppError::Io`] when the list cannot be saved.
    pub fn set_pinned(&self, id: &str, pinned: bool) -> Result<Project, AppError> {
        let mut projects = self.projects.lock().map_err(|_| poisoned())?;
        self.change(&mut projects, id, |p| p.pinned = pinned)
    }

    /// The project `id`.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] for an unknown id.
    pub fn get(&self, id: &str) -> Result<Project, AppError> {
        let projects = self.projects.lock().map_err(|_| poisoned())?;
        projects.iter().find(|p| p.id == id).cloned().ok_or_else(not_found)
    }

    /// Applies `edit` to a copy of project `id`, saves, then keeps it.
    fn change(
        &self,
        projects: &mut Vec<Project>,
        id: &str,
        edit: impl FnOnce(&mut Project),
    ) -> Result<Project, AppError> {
        let index = projects.iter().position(|p| p.id == id).ok_or_else(not_found)?;
        let mut next = projects.clone();
        let project = &mut next[index];
        edit(project);
        let changed = project.clone();
        save(&self.path, &next)?;
        *projects = next;
        Ok(changed)
    }
}

/// An id unused in `projects`, from the time it was added.
fn new_id(projects: &[Project], at: u64) -> String {
    let mut n = at;
    loop {
        let id = format!("{n:x}");
        if projects.iter().all(|p| p.id != id) {
            return id;
        }
        n += 1;
    }
}

fn not_found() -> AppError {
    AppError::NotFound("This project is no longer in the list.".into())
}

fn poisoned() -> AppError {
    AppError::Internal("The project list is unavailable after an earlier failure. Restart the launcher.".into())
}
