//! File system helpers shared by the modules: atomic writes and folder checks.

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use crate::AppError;

/// Writes `bytes` to `path` atomically: to a temporary file in the same folder, flushed to disk, then renamed over
/// `path`. A crash leaves either the old file or the new one, never half of one.
///
/// # Errors
///
/// When the folder cannot be created or written to.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), AppError> {
    let dir = path
        .parent()
        .ok_or_else(|| AppError::Internal(format!("{} has no parent folder.", path.display())))?;
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile_in(dir, path)?;
    tmp.1.write_all(bytes)?;
    tmp.1.sync_all()?;
    drop(tmp.1);
    fs::rename(&tmp.0, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp.0);
    })?;
    Ok(())
}

/// A new file next to `target`, named after it, that no other writer uses.
fn tempfile_in(dir: &Path, target: &Path) -> Result<(std::path::PathBuf, File), AppError> {
    let name = target
        .file_name()
        .map_or_else(|| "file".into(), |n| n.to_string_lossy().into_owned());
    for attempt in 0..100u32 {
        let candidate = dir.join(format!(".{name}.{}.{attempt}.tmp", std::process::id()));
        match File::options().write(true).create_new(true).open(&candidate) {
            Ok(file) => return Ok((candidate, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }
    }
    Err(AppError::Internal(format!(
        "No temporary file could be created in {}.",
        dir.display()
    )))
}

/// Checks that `dir` is an absolute folder the launcher can write to, creating it if needed.
///
/// # Errors
///
/// [`AppError::InvalidInput`] when the path is relative, is a file, or cannot be written to.
pub fn ensure_writable_dir(dir: &Path) -> Result<(), AppError> {
    if !dir.is_absolute() {
        return Err(AppError::InvalidInput(format!("{} is not a full path.", dir.display())));
    }
    if dir.exists() && !dir.is_dir() {
        return Err(AppError::InvalidInput(format!(
            "{} is a file, not a folder.",
            dir.display()
        )));
    }
    let unwritable =
        |e: std::io::Error| AppError::InvalidInput(format!("The launcher cannot write to {}: {e}.", dir.display()));
    fs::create_dir_all(dir).map_err(unwritable)?;
    let probe = dir.join(format!(".aylo-write-test-{}", std::process::id()));
    File::create(&probe).map_err(unwritable)?;
    fs::remove_file(&probe).map_err(unwritable)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_replaces_atomically() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("file.json");

        write_atomic(&path, b"one").unwrap();
        write_atomic(&path, b"two").unwrap();

        assert_eq!(fs::read(&path).unwrap(), b"two");
        let leftovers: Vec<_> = fs::read_dir(path.parent().unwrap()).unwrap().collect();
        assert_eq!(leftovers.len(), 1, "no temporary file is left behind");
    }

    #[test]
    fn accepts_a_writable_folder_and_creates_it() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("a").join("b");
        ensure_writable_dir(&target).unwrap();
        assert!(target.is_dir());
    }

    #[test]
    fn refuses_a_relative_path_and_a_file() {
        assert!(matches!(
            ensure_writable_dir(Path::new("relative")),
            Err(AppError::InvalidInput(_))
        ));
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("file");
        fs::write(&file, "x").unwrap();
        assert!(matches!(ensure_writable_dir(&file), Err(AppError::InvalidInput(_))));
    }

    #[cfg(unix)]
    #[test]
    fn refuses_a_read_only_folder() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let locked = dir.path().join("locked");
        fs::create_dir(&locked).unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o500)).unwrap();
        let result = ensure_writable_dir(&locked);
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(matches!(result, Err(AppError::InvalidInput(_))));
    }
}
