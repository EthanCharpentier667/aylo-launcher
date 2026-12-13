//! Creating a game folder from a template of an installed engine (LCH-09). The copy is the whole game: nothing in it
//! is renamed (the engine contract). It is made in a hidden folder, then renamed into place: a failed copy leaves
//! nothing.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::AppError;
use crate::fsx::ensure_writable_dir;

use super::is_game_folder;

/// The folder of an install that holds the templates.
pub const TEMPLATES_DIR: &str = "templates";
/// Prefix of the hidden folder a project is copied to before it is renamed into place.
const CREATING: &str = ".creating-";
/// The longest project name, in characters.
const MAX_NAME: usize = 100;

/// A template of an install, as the New project dialog shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateInfo {
    /// The folder name in `templates/`.
    pub id: String,
    pub name: String,
    /// Empty for a template the launcher does not know.
    pub description: String,
}

/// The templates the launcher knows, in the order it shows them, with their name and description.
const KNOWN: [(&str, &str, &str); 2] = [
    (
        "game",
        "Empty game",
        "A game with nothing in it yet, ready for your first script.",
    ),
    (
        "star_catcher",
        "Star Catcher",
        "The Quickstart game of the manual: catch the falling stars, then make it yours.",
    ),
];

fn describe(id: &str) -> TemplateInfo {
    KNOWN.iter().find(|(known, ..)| *known == id).map_or_else(
        || {
            let words = id.replace(['_', '-'], " ");
            let mut chars = words.chars();
            let name = chars
                .next()
                .map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect());
            TemplateInfo {
                id: id.to_owned(),
                name,
                description: String::new(),
            }
        },
        |(id, name, description)| TemplateInfo {
            id: (*id).to_owned(),
            name: (*name).to_owned(),
            description: (*description).to_owned(),
        },
    )
}

/// The templates of the install at `install`: the known ones first, then the others by name. Hidden folders and
/// files are skipped.
///
/// # Errors
///
/// [`AppError::NotFound`] when the install has no `templates/` folder.
pub fn list_templates(install: &Path) -> Result<Vec<TemplateInfo>, AppError> {
    let dir = install.join(TEMPLATES_DIR);
    let entries = fs::read_dir(&dir).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => AppError::NotFound("This engine version has no templates.".into()),
        _ => AppError::Io(e),
    })?;
    let mut templates: Vec<TemplateInfo> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| !name.starts_with('.'))
        .map(|id| describe(&id))
        .collect();
    templates.sort_by_key(|t| {
        (
            KNOWN.iter().position(|(id, ..)| *id == t.id).unwrap_or(KNOWN.len()),
            t.name.to_lowercase(),
        )
    });
    Ok(templates)
}

/// The folder of template `id` in the install at `install`.
///
/// # Errors
///
/// [`AppError::NotFound`] when the install has no such template.
pub fn template_dir(install: &Path, id: &str) -> Result<PathBuf, AppError> {
    if list_templates(install)?.iter().any(|t| t.id == id) {
        Ok(install.join(TEMPLATES_DIR).join(id))
    } else {
        Err(AppError::NotFound(format!(
            "This engine version has no template named {id}."
        )))
    }
}

/// Checks a project name and returns it trimmed. It becomes a folder name, so it must be one on every system.
///
/// # Errors
///
/// [`AppError::InvalidInput`] with what to change.
pub fn check_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();
    let invalid = |why: &str| Err(AppError::InvalidInput(why.to_owned()));
    if name.is_empty() {
        return invalid("Give the project a name.");
    }
    if name.chars().count() > MAX_NAME {
        return invalid(&format!("Use a name of at most {MAX_NAME} characters."));
    }
    if let Some(c) = name
        .chars()
        .find(|c| matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control())
    {
        let shown = if c.is_control() {
            "control characters".to_owned()
        } else {
            c.to_string()
        };
        return invalid(&format!("A project name cannot contain {shown}."));
    }
    if name.starts_with('.') {
        return invalid("A project name cannot start with a dot.");
    }
    if name.ends_with('.') {
        return invalid("A project name cannot end with a dot.");
    }
    let stem = name.split('.').next().unwrap_or(name).trim_end().to_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.len() == 4
            && stem.ends_with(|c: char| c.is_ascii_digit()));
    if reserved {
        return invalid(&format!("{name} is reserved by Windows. Choose another name."));
    }
    Ok(name.to_owned())
}

/// Where a project named `name` would be created in `location`, once the name is checked.
///
/// # Errors
///
/// Those of [`check_name`]; [`AppError::Conflict`] when that folder already exists.
pub fn target(location: &Path, name: &str) -> Result<PathBuf, AppError> {
    let name = check_name(name)?;
    let target = location.join(&name);
    if target.exists() {
        return Err(AppError::Conflict(format!(
            "A folder named {name} already exists in {}. Choose another name.",
            location.display()
        )));
    }
    Ok(target)
}

/// Copies the template at `template` to a new folder `name` in `location`, and returns its path.
///
/// # Errors
///
/// Those of [`target`]; [`AppError::InvalidInput`] when `location` is not a folder the launcher can write to;
/// [`AppError::InvalidPackage`] when the template is not a game; [`AppError::Io`] when the copy fails. Nothing is
/// left behind then.
pub fn create(template: &Path, location: &Path, name: &str) -> Result<PathBuf, AppError> {
    if !is_game_folder(template) {
        return Err(AppError::InvalidPackage(format!(
            "The template {} is not a game: it has no project.luau.",
            template.display()
        )));
    }
    ensure_writable_dir(location)?;
    let target = target(location, name)?;
    let staging = staging_dir(location, name)?;
    let result = copy_tree(template, &staging).and_then(|()| {
        if target.exists() {
            return Err(AppError::Conflict(format!(
                "A folder named {} appeared in {} while the project was being created.",
                name.trim(),
                location.display()
            )));
        }
        fs::rename(&staging, &target).map_err(AppError::from)
    });
    if let Err(error) = result {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }
    Ok(target)
}

fn staging_dir(location: &Path, name: &str) -> Result<PathBuf, AppError> {
    for attempt in 0..100u32 {
        let candidate = location.join(format!("{CREATING}{}-{}-{attempt}", name.trim(), std::process::id()));
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }
    }
    Err(AppError::Internal(format!(
        "No temporary folder could be created in {}.",
        location.display()
    )))
}

/// Copies the contents of `from` into the existing folder `to`. Files keep their permissions; symbolic links stay
/// links on Unix.
fn copy_tree(from: &Path, to: &Path) -> Result<(), AppError> {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let source = entry.path();
        let dest = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            fs::create_dir(&dest)?;
            copy_tree(&source, &dest)?;
        } else if kind.is_symlink() {
            copy_link(&source, &dest)?;
        } else {
            fs::copy(&source, &dest)?;
        }
    }
    Ok(())
}

#[cfg(unix)]
fn copy_link(source: &Path, dest: &Path) -> Result<(), AppError> {
    std::os::unix::fs::symlink(fs::read_link(source)?, dest)?;
    Ok(())
}

#[cfg(not(unix))]
fn copy_link(source: &Path, dest: &Path) -> Result<(), AppError> {
    fs::copy(source, dest)?;
    Ok(())
}
