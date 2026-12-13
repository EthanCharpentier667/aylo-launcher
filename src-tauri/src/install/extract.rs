//! Extracting an engine zip safely (`docs/engine-contract.md`, Inside the zip): Unix modes and symbolic links kept,
//! no path may leave the target folder, and cancelling stops between entries.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use zip::ZipArchive;

use crate::AppError;

fn bad(message: impl Into<String>) -> AppError {
    AppError::InvalidPackage(message.into())
}

/// The total size of the zip's files once extracted.
///
/// # Errors
///
/// When the file is not a readable zip.
pub fn uncompressed_size(zip: &Path) -> Result<u64, AppError> {
    let mut archive = open(zip)?;
    let mut total = 0u64;
    for i in 0..archive.len() {
        let entry = archive
            .by_index_raw(i)
            .map_err(|e| bad(format!("The engine zip is damaged: {e}.")))?;
        total = total.saturating_add(entry.size());
    }
    Ok(total)
}

fn open(zip: &Path) -> Result<ZipArchive<File>, AppError> {
    ZipArchive::new(File::open(zip)?).map_err(|e| bad(format!("The download is not a valid zip: {e}.")))
}

/// Whether `path`, made only of normal components, stays inside its base once `..` are applied.
fn stays_inside(path: &Path) -> bool {
    let mut depth = 0usize;
    for component in path.components() {
        match component {
            Component::Normal(_) => depth += 1,
            Component::CurDir => {}
            Component::ParentDir => {
                if depth == 0 {
                    return false;
                }
                depth -= 1;
            }
            Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    true
}

/// Extracts `zip` into `target`, which must exist and be empty. Every entry must sit under `root/` (the folder named
/// like the zip). Calls `progress(done, total)` after each entry.
///
/// # Errors
///
/// [`AppError::InvalidPackage`] for a path or a link leaving `target/root`, an entry outside `root`, or a damaged
/// zip; [`AppError::Cancelled`] when `cancel` is set; [`AppError::Io`] for the disk.
pub fn extract(
    zip: &Path,
    target: &Path,
    root: &str,
    cancel: &AtomicBool,
    mut progress: impl FnMut(usize, usize),
) -> Result<(), AppError> {
    let mut archive = open(zip)?;
    let total = archive.len();
    let mut buffer = vec![0u8; 256 * 1024];
    for i in 0..total {
        if cancel.load(Ordering::Relaxed) {
            return Err(AppError::Cancelled);
        }
        let mut entry = archive
            .by_index(i)
            .map_err(|e| bad(format!("The engine zip is damaged: {e}.")))?;
        let name = entry
            .name()
            .map_or_else(|_| format!("entry {i}"), std::borrow::Cow::into_owned);
        let relative = entry
            .enclosed_name()
            .ok_or_else(|| bad(format!("The engine zip holds a path that leaves its folder: {name}.")))?;
        if relative.components().next() != Some(Component::Normal(root.as_ref())) {
            return Err(bad(format!("The engine zip holds {name}, outside its folder {root}.")));
        }
        let out = target.join(&relative);

        if entry.is_dir() {
            fs::create_dir_all(&out)?;
        } else if entry.is_symlink() {
            let mut link = String::new();
            entry
                .read_to_string(&mut link)
                .map_err(|e| bad(format!("The link {name} is unreadable: {e}.")))?;
            let link = PathBuf::from(link);
            // The link, seen from its folder, must stay inside the engine's folder.
            let resolved = relative.parent().unwrap_or(Path::new("")).join(&link);
            if link.is_absolute() || !stays_inside(&resolved) || resolved.components().next().is_none() {
                return Err(bad(format!("The link {name} points outside the engine's folder.")));
            }
            if let Some(parent) = out.parent() {
                fs::create_dir_all(parent)?;
            }
            make_symlink(&link, &out, &name)?;
        } else {
            if let Some(parent) = out.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut file = File::create(&out)?;
            loop {
                if cancel.load(Ordering::Relaxed) {
                    return Err(AppError::Cancelled);
                }
                let read = match entry.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(read) => read,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(bad(format!("{name} could not be extracted: {e}."))),
                };
                file.write_all(&buffer[..read])?;
            }
            file.flush()?;
        }
        set_mode(&out, entry.unix_mode(), entry.is_symlink())?;
        progress(i + 1, total);
    }
    Ok(())
}

#[cfg(unix)]
fn make_symlink(link: &Path, out: &Path, _name: &str) -> Result<(), AppError> {
    std::os::unix::fs::symlink(link, out)?;
    Ok(())
}

#[cfg(not(unix))]
fn make_symlink(_link: &Path, _out: &Path, name: &str) -> Result<(), AppError> {
    Err(bad(format!(
        "The engine zip holds a symbolic link, {name}, which this system cannot create."
    )))
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: Option<u32>, symlink: bool) -> Result<(), AppError> {
    use std::os::unix::fs::PermissionsExt;
    if let (Some(mode), false) = (mode, symlink) {
        fs::set_permissions(path, fs::Permissions::from_mode(mode & 0o7777))?;
    }
    Ok(())
}

#[cfg(not(unix))]
#[allow(
    clippy::unnecessary_wraps,
    reason = "the same signature as the Unix version, which can fail"
)]
fn set_mode(_path: &Path, _mode: Option<u32>, _symlink: bool) -> Result<(), AppError> {
    Ok(())
}
