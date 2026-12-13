//! The list of projects, their engine version, and creating one from a template (LCH-08, LCH-09).
//!
//! The list lives in the launcher's data (`projects.json`), never in a game folder (D8). A game folder is any folder
//! with a `project.luau`; that file is never parsed (the engine contract).

pub mod template;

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

    /// Forgets every project. Their folders and files are never touched.
    ///
    /// # Errors
    ///
    /// [`AppError::Io`] when the list cannot be saved.
    pub fn clear(&self) -> Result<(), AppError> {
        let mut projects = self.projects.lock().map_err(|_| poisoned())?;
        save(&self.path, &[])?;
        projects.clear();
        Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    struct Env {
        dir: tempfile::TempDir,
        store: ProjectStore,
    }

    impl Env {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let store = ProjectStore::new(dir.path().join(PROJECTS_FILE), Vec::new());
            Self { dir, store }
        }

        fn file(&self) -> PathBuf {
            self.dir.path().join(PROJECTS_FILE)
        }

        /// A game folder named `name`, with a script the launcher must never touch.
        fn game(&self, name: &str) -> PathBuf {
            let path = self.dir.path().join(name);
            fs::create_dir_all(path.join("scripts")).unwrap();
            fs::write(path.join(PROJECT_FILE), "return { name = \"x\" }\n").unwrap();
            fs::write(path.join("scripts").join("main.luau"), "print(1)\n").unwrap();
            path
        }

        fn reload(&self) -> Vec<Project> {
            let (projects, problem) = load(&self.file()).unwrap();
            assert_eq!(problem, None);
            projects
        }
    }

    #[test]
    fn clearing_forgets_every_project_and_keeps_their_folders() {
        let env = Env::new();
        let a = env.game("Alpha");
        env.store.add(&a, None).unwrap();
        env.store.add(&env.game("Beta"), None).unwrap();

        env.store.clear().unwrap();

        assert_eq!(env.store.list(&installed(&[])).unwrap().len(), 0);
        assert_eq!(env.reload(), Vec::<Project>::new());
        assert!(a.join(PROJECT_FILE).is_file() && a.join("scripts").join("main.luau").is_file());
    }

    fn installed(versions: &[&str]) -> HashSet<String> {
        versions.iter().map(|v| (*v).to_owned()).collect()
    }

    #[test]
    fn adds_a_game_folder_with_the_given_engine_and_keeps_it_after_a_restart() {
        let env = Env::new();
        let path = env.game("Space Game");

        let project = env.store.add(&path, Some("0.1.0".into())).unwrap();

        assert_eq!(project.name, "Space Game");
        assert_eq!(project.engine.as_deref(), Some("0.1.0"));
        assert_eq!(project.path, path);
        assert!(!project.pinned);
        assert_eq!(project.last_opened_at, None);
        assert_eq!(env.reload(), vec![project]);
    }

    #[test]
    fn adding_a_folder_twice_returns_the_first_project() {
        let env = Env::new();
        let path = env.game("game");
        let first = env.store.add(&path, None).unwrap();

        let again = env
            .store
            .add(&path.join("scripts").join(".."), Some("0.2.0".into()))
            .unwrap();

        assert_eq!(again, first);
        assert_eq!(env.reload().len(), 1);
    }

    #[test]
    fn refuses_folders_that_are_not_games() {
        let env = Env::new();
        let empty = env.dir.path().join("empty");
        fs::create_dir(&empty).unwrap();
        let file = env.game("game").join(PROJECT_FILE);

        let not_game = env.store.add(&empty, None).unwrap_err();
        assert_eq!(not_game.kind(), "invalid_input");
        assert!(not_game.to_string().contains("project.luau"));
        assert_eq!(env.store.add(&file, None).unwrap_err().kind(), "invalid_input");
        assert_eq!(
            env.store.add(Path::new("relative/game"), None).unwrap_err().kind(),
            "invalid_input"
        );
        assert_eq!(
            env.store.add(&env.dir.path().join("gone"), None).unwrap_err().kind(),
            "not_found"
        );
        assert!(!env.file().exists());
    }

    #[test]
    fn reports_a_missing_folder_and_a_missing_engine() {
        let env = Env::new();
        let ok = env.store.add(&env.game("ok"), Some("0.1.0".into())).unwrap();
        let other_engine = env.store.add(&env.game("other"), Some("0.2.0".into())).unwrap();
        let no_engine = env.store.add(&env.game("none"), None).unwrap();
        let gone_path = env.game("gone");
        let gone = env.store.add(&gone_path, Some("0.1.0".into())).unwrap();
        fs::remove_dir_all(&gone_path).unwrap();

        let list = env.store.list(&installed(&["0.1.0"])).unwrap();
        let status = |id: &str| list.iter().find(|e| e.project.id == id).unwrap().status;

        assert_eq!(status(&ok.id), ProjectStatus::Ok);
        assert_eq!(status(&other_engine.id), ProjectStatus::MissingEngine);
        assert_eq!(status(&no_engine.id), ProjectStatus::MissingEngine);
        assert_eq!(status(&gone.id), ProjectStatus::MissingFolder);
    }

    #[test]
    fn a_folder_that_lost_its_project_file_is_missing() {
        let env = Env::new();
        let path = env.game("game");
        env.store.add(&path, Some("0.1.0".into())).unwrap();
        fs::remove_file(path.join(PROJECT_FILE)).unwrap();

        let list = env.store.list(&installed(&["0.1.0"])).unwrap();
        assert_eq!(list[0].status, ProjectStatus::MissingFolder);
    }

    #[test]
    fn removing_forgets_the_project_and_leaves_its_files() {
        let env = Env::new();
        let path = env.game("game");
        let project = env.store.add(&path, None).unwrap();

        env.store.remove(&project.id).unwrap();

        assert_eq!(env.reload(), Vec::new());
        assert!(path.join(PROJECT_FILE).is_file());
        assert_eq!(
            fs::read_to_string(path.join("scripts").join("main.luau")).unwrap(),
            "print(1)\n"
        );
        assert_eq!(env.store.remove(&project.id).unwrap_err().kind(), "not_found");
    }

    #[test]
    fn relocates_a_moved_project() {
        let env = Env::new();
        let old = env.game("old");
        let project = env.store.add(&old, Some("0.1.0".into())).unwrap();
        let new = env.dir.path().join("Renamed");
        fs::rename(&old, &new).unwrap();

        let moved = env.store.relocate(&project.id, &new).unwrap();

        assert_eq!(moved.id, project.id);
        assert_eq!(moved.path, new);
        assert_eq!(moved.name, "Renamed");
        assert_eq!(moved.engine.as_deref(), Some("0.1.0"));
        assert_eq!(env.reload(), vec![moved]);
    }

    #[test]
    fn relocating_refuses_a_non_game_or_a_folder_already_listed() {
        let env = Env::new();
        let a = env.store.add(&env.game("a"), None).unwrap();
        let b = env.game("b");
        env.store.add(&b, None).unwrap();
        let empty = env.dir.path().join("empty");
        fs::create_dir(&empty).unwrap();

        assert_eq!(env.store.relocate(&a.id, &b).unwrap_err().kind(), "conflict");
        assert_eq!(env.store.relocate(&a.id, &empty).unwrap_err().kind(), "invalid_input");
        assert_eq!(
            env.store.relocate("nope", &env.game("c")).unwrap_err().kind(),
            "not_found"
        );
        assert_eq!(env.store.get(&a.id).unwrap(), a);
    }

    #[test]
    fn sets_the_engine_touches_and_pins() {
        let env = Env::new();
        let first = env.store.add(&env.game("first"), None).unwrap();
        let second = env.store.add(&env.game("second"), None).unwrap();

        assert_eq!(
            env.store
                .set_engine(&first.id, "0.1.0-alpha.1")
                .unwrap()
                .engine
                .as_deref(),
            Some("0.1.0-alpha.1")
        );
        assert_eq!(
            env.store.set_engine(&first.id, "latest").unwrap_err().kind(),
            "invalid_input"
        );
        let touched = env.store.touch(&first.id).unwrap();
        assert!(touched.last_opened_at.is_some_and(|at| at >= first.added_at));

        let order = |store: &ProjectStore| -> Vec<String> {
            store
                .list(&installed(&[]))
                .unwrap()
                .into_iter()
                .map(|e| e.project.id)
                .collect()
        };
        assert_eq!(order(&env.store), vec![first.id.clone(), second.id.clone()]);
        env.store.set_pinned(&second.id, true).unwrap();
        assert_eq!(order(&env.store), vec![second.id.clone(), first.id.clone()]);
        assert!(env.reload().iter().any(|p| p.id == second.id && p.pinned));
    }

    #[test]
    fn ids_are_unique() {
        let env = Env::new();
        let ids: HashSet<String> = (0..20)
            .map(|i| env.store.add(&env.game(&format!("g{i}")), None).unwrap().id)
            .collect();
        assert_eq!(ids.len(), 20);
    }

    #[test]
    fn a_corrupt_list_is_moved_aside() {
        let env = Env::new();
        fs::write(env.file(), "{ not json").unwrap();

        let (projects, problem) = load(&env.file()).unwrap();

        assert_eq!(projects, Vec::new());
        assert!(problem.unwrap().contains("could not be read"));
        assert!(!env.file().exists());
        let moved = fs::read_dir(env.dir.path())
            .unwrap()
            .filter_map(Result::ok)
            .any(|e| e.file_name().to_string_lossy().starts_with("projects.json.corrupt-"));
        assert!(moved);
    }

    #[test]
    fn a_missing_list_is_empty() {
        let env = Env::new();
        assert_eq!(load(&env.file()).unwrap(), (Vec::new(), None));
    }
}
