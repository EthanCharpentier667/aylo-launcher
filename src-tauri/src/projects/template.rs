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
const KNOWN: [(&str, &str, &str); 3] = [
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
    (
        "atelier",
        "Atelier",
        "The 3D demo: walk a wooden mannequin around a painter's studio, and paint it.",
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

#[cfg(test)]
mod tests {
    use super::*;

    /// An install folder with the known templates and an unknown one.
    fn install(root: &Path) -> PathBuf {
        let install = root.join("engine");
        let templates = install.join(TEMPLATES_DIR);
        for id in ["atelier", "star_catcher", "game", "zz-extra_demo"] {
            let dir = templates.join(id);
            fs::create_dir_all(dir.join("scripts")).unwrap();
            fs::write(dir.join("project.luau"), format!("-- {id}\n")).unwrap();
            fs::write(dir.join("scripts").join("main.luau"), "print(1)\n").unwrap();
        }
        fs::create_dir_all(templates.join(".hidden")).unwrap();
        fs::write(templates.join("README.md"), "not a template").unwrap();
        install
    }

    #[test]
    fn lists_known_templates_first_then_the_others() {
        let dir = tempfile::tempdir().unwrap();
        let templates = list_templates(&install(dir.path())).unwrap();

        let ids: Vec<&str> = templates.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["game", "star_catcher", "atelier", "zz-extra_demo"]);
        assert_eq!(templates[0].name, "Empty game");
        assert_eq!(templates[1].name, "Star Catcher");
        assert_eq!(templates[2].name, "Atelier");
        assert_eq!(templates[3].name, "Zz extra demo");
        assert_eq!(templates[3].description, "");
    }

    #[test]
    fn an_install_without_templates_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(list_templates(dir.path()).unwrap_err().kind(), "not_found");
        let install = install(dir.path());
        assert_eq!(template_dir(&install, "missing").unwrap_err().kind(), "not_found");
        assert_eq!(template_dir(&install, "../engine").unwrap_err().kind(), "not_found");
    }

    #[test]
    fn creates_a_whole_copy_of_the_template() {
        let dir = tempfile::tempdir().unwrap();
        let install = install(dir.path());
        let location = dir.path().join("AYLO Projects");

        let created = create(
            &template_dir(&install, "star_catcher").unwrap(),
            &location,
            "  My Game ",
        )
        .unwrap();

        assert_eq!(created, location.join("My Game"));
        assert_eq!(
            fs::read_to_string(created.join("project.luau")).unwrap(),
            "-- star_catcher\n"
        );
        assert_eq!(
            fs::read_to_string(created.join("scripts").join("main.luau")).unwrap(),
            "print(1)\n"
        );
        let names: Vec<_> = fs::read_dir(&location)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, ["My Game"]);
    }

    #[cfg(unix)]
    #[test]
    fn keeps_permissions_and_links() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let install = install(dir.path());
        let template = template_dir(&install, "game").unwrap();
        let tool = template.join("run.sh");
        fs::write(&tool, "#!/bin/sh\n").unwrap();
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
        std::os::unix::fs::symlink("run.sh", template.join("start")).unwrap();

        let created = create(&template, dir.path(), "game").unwrap();

        assert_eq!(
            fs::metadata(created.join("run.sh")).unwrap().permissions().mode() & 0o777,
            0o755
        );
        assert_eq!(fs::read_link(created.join("start")).unwrap(), Path::new("run.sh"));
    }

    #[test]
    fn refuses_an_existing_folder() {
        let dir = tempfile::tempdir().unwrap();
        let install = install(dir.path());
        let template = template_dir(&install, "game").unwrap();
        fs::create_dir(dir.path().join("Taken")).unwrap();

        let error = create(&template, dir.path(), "Taken").unwrap_err();

        assert_eq!(error.kind(), "conflict");
        assert_eq!(fs::read_dir(dir.path().join("Taken")).unwrap().count(), 0);
        assert_eq!(target(dir.path(), "Taken").unwrap_err().kind(), "conflict");
        assert_eq!(target(dir.path(), "Free").unwrap(), dir.path().join("Free"));
    }

    #[test]
    fn validates_names() {
        for bad in [
            "",
            "   ",
            "a/b",
            "a\\b",
            "a:b",
            "what?",
            "<x>",
            "tab\there",
            ".hidden",
            "end.",
            "..",
            "CON",
            "nul.txt",
            "com1",
            "LPT9",
        ] {
            assert_eq!(check_name(bad).unwrap_err().kind(), "invalid_input", "{bad:?}");
        }
        assert_eq!(check_name(&"x".repeat(101)).unwrap_err().kind(), "invalid_input");
        for good in ["My Game", "space-shooter_2", "Café 2", "console", "COM10", "v1.2 demo"] {
            assert_eq!(check_name(good).unwrap(), good);
        }
    }

    #[test]
    fn refuses_a_template_that_is_not_a_game() {
        let dir = tempfile::tempdir().unwrap();
        let template = dir.path().join("broken");
        fs::create_dir(&template).unwrap();
        assert_eq!(
            create(&template, dir.path(), "x").unwrap_err().kind(),
            "invalid_package"
        );
        assert!(!dir.path().join("x").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_failed_copy_leaves_nothing() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let install = install(dir.path());
        let template = template_dir(&install, "game").unwrap();
        let secret = template.join("scripts").join("secret.luau");
        fs::write(&secret, "x").unwrap();
        fs::set_permissions(&secret, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read(&secret).is_ok() {
            return; // Running as root: permissions are not enforced.
        }
        let location = dir.path().join("out");

        let error = create(&template, &location, "game").unwrap_err();

        assert_eq!(error.kind(), "io");
        assert_eq!(fs::read_dir(&location).unwrap().count(), 0);
        fs::set_permissions(&secret, fs::Permissions::from_mode(0o644)).unwrap();
    }

    #[test]
    fn refuses_a_location_it_cannot_use() {
        let dir = tempfile::tempdir().unwrap();
        let install = install(dir.path());
        let template = template_dir(&install, "game").unwrap();
        let file = dir.path().join("file");
        fs::write(&file, "").unwrap();
        assert_eq!(create(&template, &file, "x").unwrap_err().kind(), "invalid_input");
        assert_eq!(
            create(&template, Path::new("relative"), "x").unwrap_err().kind(),
            "invalid_input"
        );
    }
}
