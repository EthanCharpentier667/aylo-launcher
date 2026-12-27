//! Creating a game folder from a template of an installed engine (LCH-09). The engine's own `aylo-init` makes it and
//! gives the game its name; an engine older than that tool has its template copied as it is (the engine contract). It is
//! made in a hidden folder, then renamed into place: a failure leaves nothing.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Serialize;

use crate::AppError;
use crate::fsx::ensure_writable_dir;

use super::is_game_folder;

/// The folder of an install that holds the templates.
pub const TEMPLATES_DIR: &str = "templates";
/// The folder of an install that holds the command line tools.
const TOOLS_DIR: &str = "tools";
/// Prefix of the hidden folder a project is made in before it is renamed into place.
const CREATING: &str = ".creating-";
/// The project in that hidden folder: `aylo-init` wants a folder that does not exist yet.
const MADE: &str = "project";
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

/// Makes a new game named `name`, in a folder of that name in `location`, from template `id` of the install at
/// `install`, and returns its path.
///
/// # Errors
///
/// Those of [`template_dir`] and [`target`]; [`AppError::InvalidInput`] when `location` is not a folder the launcher can
/// write to; [`AppError::InvalidPackage`] when the template is not a game or when the engine's tool fails, with what it
/// says; [`AppError::Io`] when the copy fails. Nothing is left behind then.
pub fn create(install: &Path, id: &str, location: &Path, name: &str) -> Result<PathBuf, AppError> {
    let template = &template_dir(install, id)?;
    if !is_game_folder(template) {
        return Err(AppError::InvalidPackage(format!(
            "The template {} is not a game: it has no project.luau.",
            template.display()
        )));
    }
    ensure_writable_dir(location)?;
    let target = target(location, name)?;
    let staging = staging_dir(location, name)?;
    let made = staging.join(MADE);
    let tool = init_tool(install);
    let result = if tool.is_file() {
        run_init(&tool, id, &made, name.trim())
    } else {
        fs::create_dir(&made)
            .map_err(AppError::from)
            .and_then(|()| copy_tree(template, &made))
    }
    .and_then(|()| {
        if target.exists() {
            return Err(AppError::Conflict(format!(
                "A folder named {} appeared in {} while the project was being created.",
                name.trim(),
                location.display()
            )));
        }
        fs::rename(&made, &target).map_err(AppError::from)
    });
    let _ = fs::remove_dir_all(&staging);
    result.map(|()| target)
}

/// Where the install at `install` has `aylo-init`, which engines before 0.2.2 do not ship.
fn init_tool(install: &Path) -> PathBuf {
    install
        .join(TOOLS_DIR)
        .join(format!("aylo-init{}", std::env::consts::EXE_SUFFIX))
}

/// Makes the game `name` in `output` with the engine's `tool`. The name is the user's: it is one argument, after the
/// `--` that ends the options, and no shell reads it.
fn run_init(tool: &Path, id: &str, output: &Path, name: &str) -> Result<(), AppError> {
    let mut command = Command::new(tool);
    command
        .args(["--template", id, "--output"])
        .arg(output)
        .args(["--", name])
        .stdin(Stdio::null());
    hide_console(&mut command);
    let ran = command
        .output()
        .map_err(|e| AppError::InvalidPackage(format!("The engine's aylo-init could not be started: {e}.")))?;
    if ran.status.success() && is_game_folder(output) {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&ran.stderr);
    let said = said.trim();
    let said = said.strip_prefix("Error: ").unwrap_or(said);
    Err(AppError::InvalidPackage(if said.is_empty() {
        format!("The engine could not make the project ({}).", ran.status)
    } else {
        format!("The engine could not make the project: {said}")
    }))
}

/// Keeps a command line tool from opening a console window on Windows.
#[cfg(windows)]
fn hide_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console(_: &mut Command) {}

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

        let created = create(&install, "star_catcher", &location, "  My Game ").unwrap();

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

        let created = create(&install, "game", dir.path(), "game").unwrap();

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
        fs::create_dir(dir.path().join("Taken")).unwrap();

        let error = create(&install, "game", dir.path(), "Taken").unwrap_err();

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
        let install = install(dir.path());
        fs::create_dir(install.join(TEMPLATES_DIR).join("broken")).unwrap();
        assert_eq!(
            create(&install, "broken", dir.path(), "x").unwrap_err().kind(),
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

        let error = create(&install, "game", &location, "game").unwrap_err();

        assert_eq!(error.kind(), "io");
        assert_eq!(fs::read_dir(&location).unwrap().count(), 0);
        fs::set_permissions(&secret, fs::Permissions::from_mode(0o644)).unwrap();
    }

    #[test]
    fn refuses_a_location_it_cannot_use() {
        let dir = tempfile::tempdir().unwrap();
        let install = install(dir.path());
        let file = dir.path().join("file");
        fs::write(&file, "").unwrap();
        assert_eq!(
            create(&install, "game", &file, "x").unwrap_err().kind(),
            "invalid_input"
        );
        assert_eq!(
            create(&install, "game", Path::new("relative"), "x").unwrap_err().kind(),
            "invalid_input"
        );
    }

    /// Gives the install an `aylo-init` that runs `script`, a shell script.
    #[cfg(unix)]
    fn with_init(install: &Path, script: &str) {
        use std::os::unix::fs::PermissionsExt;
        let tool = init_tool(install);
        fs::create_dir_all(tool.parent().unwrap()).unwrap();
        fs::write(&tool, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_engine_makes_the_project_when_it_can() {
        let dir = tempfile::tempdir().unwrap();
        let install = install(dir.path());
        // Writes each of its arguments on a line of the project.luau it makes.
        with_init(
            &install,
            r#"[ -e "$4" ] && exit 84; mkdir "$4"; printf '%s\n' "$@" > "$4/project.luau""#,
        );
        let location = dir.path().join("out");

        for name in ["Bob's café 🚀", "--help", "$(touch hacked) `x`"] {
            let created = create(&install, "star_catcher", &location, &format!(" {name} ")).unwrap();

            assert_eq!(created, location.join(name));
            let given = fs::read_to_string(created.join("project.luau")).unwrap();
            let given: Vec<&str> = given.lines().collect();
            assert_eq!(given[..3], ["--template", "star_catcher", "--output"]);
            assert!(Path::new(given[3]).starts_with(&location), "{}", given[3]);
            assert_eq!(given[4..], ["--", name]);
        }
        assert_eq!(fs::read_dir(&location).unwrap().count(), 3);
    }

    #[cfg(unix)]
    #[test]
    fn a_tool_that_fails_is_reported_and_leaves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let install = install(dir.path());
        let location = dir.path().join("out");
        for (script, message) in [
            (
                r#"mkdir "$4"; echo "Error: the disk is full" >&2; exit 84"#,
                "The engine could not make the project: the disk is full",
            ),
            ("exit 3", "The engine could not make the project (exit status: 3)."),
            // Says it worked, but made nothing.
            ("exit 0", "The engine could not make the project (exit status: 0)."),
        ] {
            with_init(&install, script);

            let error = create(&install, "game", &location, "Space Miner").unwrap_err();

            assert_eq!(error.kind(), "invalid_package");
            assert_eq!(error.to_string(), message);
            assert_eq!(fs::read_dir(&location).unwrap().count(), 0);
        }
    }
}
