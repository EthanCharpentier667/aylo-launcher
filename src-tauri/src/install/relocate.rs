//! Moving the installed engines to another folder, when the engines folder of the settings changes.

use std::fs;
use std::io;
use std::path::Path;

use super::{INSTALLING, engine_dir, list_installed};
use crate::AppError;

/// Moves every installed engine of `from` into `to`, and returns the versions moved. Each version is either in its
/// old folder or in its new one, never half: a rename when both are on the same disk, otherwise a copy into a
/// temporary folder of `to`, renamed into place, then the old one deleted. On a failure the versions already moved
/// go back, so the engines stay together. Blocking: run it off the async runtime.
///
/// # Errors
///
/// [`AppError::Conflict`] when `to` already has one of the versions (nothing moves then), [`AppError::Io`] when a
/// copy fails.
pub fn move_installed(from: &Path, to: &Path) -> Result<Vec<String>, AppError> {
    if same_folder(from, to) {
        return Ok(Vec::new());
    }
    let versions: Vec<String> = list_installed(from).into_iter().map(|e| e.version).collect();
    if let Some(taken) = versions.iter().find(|v| engine_dir(to, v).exists()) {
        return Err(AppError::Conflict(format!(
            "{} already has a folder named {taken}. Remove it or choose another folder.",
            to.display()
        )));
    }
    fs::create_dir_all(to)?;

    let mut moved: Vec<String> = Vec::new();
    for version in &versions {
        if let Err(error) = move_dir(&engine_dir(from, version), &engine_dir(to, version), to, version) {
            for back in moved.iter().rev() {
                if let Err(e) = move_dir(&engine_dir(to, back), &engine_dir(from, back), from, back) {
                    tracing::error!(version = back, "a moved engine could not be moved back: {e}");
                }
            }
            return Err(error);
        }
        tracing::info!(version, ?to, "engine moved");
        moved.push(version.clone());
    }
    Ok(moved)
}

fn same_folder(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Moves the folder `source` to `target`, inside `target_root`.
fn move_dir(source: &Path, target: &Path, target_root: &Path, version: &str) -> Result<(), AppError> {
    if fs::rename(source, target).is_ok() {
        return Ok(());
    }
    // Another disk, most likely: copy beside the target, then rename it into place.
    let temp = target_root.join(format!("{INSTALLING}{version}-move-{}", std::process::id()));
    let copied = copy_tree(source, &temp).and_then(|()| fs::rename(&temp, target));
    if let Err(e) = copied {
        let _ = fs::remove_dir_all(&temp);
        return Err(AppError::Io(io::Error::new(
            e.kind(),
            format!("engine {version} could not be copied to {}: {e}", target_root.display()),
        )));
    }
    if let Err(e) = fs::remove_dir_all(source) {
        // The copy is in place; the old folder is only a leftover.
        tracing::warn!(?source, "the old folder of a moved engine could not be deleted: {e}");
    }
    Ok(())
}

/// Copies a folder with its permissions, keeping symbolic links as links.
fn copy_tree(source: &Path, target: &Path) -> io::Result<()> {
    fs::create_dir(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let from = entry.path();
        let to = target.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            copy_link(&from, &to)?;
        } else if kind.is_dir() {
            copy_tree(&from, &to)?;
        } else {
            fs::copy(&from, &to)?;
        }
    }
    fs::set_permissions(target, fs::metadata(source)?.permissions())
}

#[cfg(unix)]
fn copy_link(from: &Path, to: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(fs::read_link(from)?, to)
}

#[cfg(not(unix))]
fn copy_link(from: &Path, to: &Path) -> io::Result<()> {
    // The Windows engines hold no links; copy what one points to rather than fail.
    fs::copy(from, to).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::install::tests::engine_entries;

    /// A minimal installed engine: its manifest, a file, and on Unix a link.
    fn install(engines: &Path, version: &str) {
        let dir = engine_dir(engines, version);
        fs::create_dir_all(dir.join("runtime")).unwrap();
        fs::write(dir.join("manifest.json"), engine_entries(version).1).unwrap();
        fs::write(dir.join("runtime").join("aylo-runtime"), b"runtime").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("aylo-runtime", dir.join("runtime").join("link")).unwrap();
    }

    fn versions(engines: &Path) -> Vec<String> {
        list_installed(engines).into_iter().map(|e| e.version).collect()
    }

    #[test]
    fn moves_every_installed_version() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("old"), dir.path().join("new"));
        install(&from, "0.1.0");
        install(&from, "0.2.0");
        fs::create_dir_all(from.join("not-an-engine")).unwrap();

        let moved = move_installed(&from, &to).unwrap();

        assert_eq!(moved, ["0.2.0", "0.1.0"]);
        assert_eq!(versions(&to), ["0.2.0", "0.1.0"]);
        assert_eq!(versions(&from), Vec::<String>::new());
        assert!(from.join("not-an-engine").is_dir(), "what is not an engine stays");
        assert_eq!(fs::read(to.join("0.1.0/runtime/aylo-runtime")).unwrap(), b"runtime");
        #[cfg(unix)]
        assert_eq!(
            fs::read_link(to.join("0.1.0/runtime/link")).unwrap(),
            Path::new("aylo-runtime")
        );
    }

    #[test]
    fn copies_a_tree_with_its_links() {
        let dir = tempfile::tempdir().unwrap();
        install(&dir.path().join("a"), "0.1.0");
        let target = dir.path().join("copy");

        copy_tree(&dir.path().join("a").join("0.1.0"), &target).unwrap();

        assert_eq!(fs::read(target.join("runtime/aylo-runtime")).unwrap(), b"runtime");
        assert!(target.join("manifest.json").is_file());
        #[cfg(unix)]
        assert!(fs::symlink_metadata(target.join("runtime/link")).unwrap().is_symlink());
    }

    #[test]
    fn refuses_a_folder_that_has_one_of_the_versions() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("old"), dir.path().join("new"));
        install(&from, "0.1.0");
        install(&from, "0.2.0");
        fs::create_dir_all(to.join("0.2.0")).unwrap();

        let error = move_installed(&from, &to).unwrap_err();

        assert_eq!(error.kind(), "conflict");
        assert_eq!(versions(&from), ["0.2.0", "0.1.0"], "nothing moved");
    }

    #[test]
    fn moving_to_the_same_folder_does_nothing() {
        let dir = tempfile::tempdir().unwrap();
        install(dir.path(), "0.1.0");
        assert_eq!(move_installed(dir.path(), dir.path()).unwrap(), Vec::<String>::new());
        assert_eq!(versions(dir.path()), ["0.1.0"]);
    }
}
