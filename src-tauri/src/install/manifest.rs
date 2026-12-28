//! `manifest.json` of an engine package (`docs/engine-contract.md`, Inside the zip): what it is, and the SHA-256 of
//! every file, which proves an install is whole.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Deserialize;

use crate::AppError;
use crate::catalog::contract;
use crate::catalog::platform::Platform;

use super::checksums::sha256_file;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub base_version: Option<String>,
    #[serde(default)]
    pub commit: Option<String>,
    pub platform: String,
    pub arch: String,
    /// What the engine needs the launcher to know; the first contract for a version that does not say.
    #[serde(default = "first_contract")]
    pub launcher_contract: u32,
    #[serde(default)]
    pub files: Vec<ManifestFile>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct ManifestFile {
    pub path: String,
    pub sha256: String,
}

fn first_contract() -> u32 {
    1
}

fn bad(message: impl Into<String>) -> AppError {
    AppError::InvalidPackage(message.into())
}

/// Reads `<dir>/manifest.json`.
///
/// # Errors
///
/// [`AppError::InvalidPackage`] when it is missing or not the expected JSON.
pub fn read(dir: &Path) -> Result<Manifest, AppError> {
    let text = std::fs::read_to_string(dir.join("manifest.json"))
        .map_err(|e| bad(format!("The engine has no readable manifest.json: {e}.")))?;
    serde_json::from_str(&text).map_err(|e| bad(format!("The engine's manifest.json is not valid: {e}.")))
}

/// A manifest path (always with `/`) as a path under `dir`, refusing anything that could leave it.
fn local_path(dir: &Path, path: &str) -> Result<PathBuf, AppError> {
    let mut out = dir.to_path_buf();
    for part in path.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.contains('\\') || part.contains(':') {
            return Err(bad(format!("The manifest lists a path that is not safe: {path}.")));
        }
        out.push(part);
    }
    Ok(out)
}

/// Checks that `dir` holds the engine `version` for `platform`, that this launcher knows its contract, and that every
/// file of its manifest is there with its SHA-256. Calls `progress(done, total)` after each file.
///
/// # Errors
///
/// [`AppError::InvalidPackage`] for a mismatch or a missing file, [`AppError::Checksum`] for a damaged file,
/// [`AppError::Cancelled`] when `cancel` is set.
pub fn verify(
    dir: &Path,
    version: &str,
    platform: Platform,
    cancel: &AtomicBool,
    mut progress: impl FnMut(usize, usize),
) -> Result<Manifest, AppError> {
    let manifest = read(dir)?;
    if let Some(reason) = contract::needs_newer_launcher(manifest.launcher_contract) {
        return Err(bad(reason));
    }
    let expect = |what: &str, found: &str, wanted: &str| {
        if found == wanted {
            Ok(())
        } else {
            Err(bad(format!(
                "The engine's manifest says {what} {found}, but {wanted} was expected."
            )))
        }
    };
    expect("name", &manifest.name, "aylo-engine")?;
    expect("version", &manifest.version, version)?;
    expect("platform", &manifest.platform, platform.os.as_str())?;
    expect("arch", &manifest.arch, platform.arch.as_str())?;

    let total = manifest.files.len();
    for (i, file) in manifest.files.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(AppError::Cancelled);
        }
        let path = local_path(dir, &file.path)?;
        if !path.exists() {
            return Err(bad(format!("The engine is missing {}.", file.path)));
        }
        if !sha256_file(&path)?.eq_ignore_ascii_case(&file.sha256) {
            return Err(AppError::Checksum(format!(
                "{} is damaged: its checksum does not match.",
                file.path
            )));
        }
        progress(i + 1, total);
    }
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::platform::{Arch, Os};

    const LINUX: Platform = Platform {
        os: Os::Linux,
        arch: Arch::X86_64,
    };

    /// Verifies an engine without files whose manifest has `extra` in it.
    fn verify_with(extra: &str) -> Result<Manifest, AppError> {
        let dir = tempfile::tempdir().unwrap();
        let text = format!(r#"{{"name":"aylo-engine","version":"0.2.4","platform":"linux","arch":"x86_64"{extra}}}"#);
        std::fs::write(dir.path().join("manifest.json"), text).unwrap();
        verify(dir.path(), "0.2.4", LINUX, &AtomicBool::new(false), |_, _| {})
    }

    #[test]
    fn a_manifest_without_a_contract_follows_the_first_one() {
        assert_eq!(verify_with("").unwrap().launcher_contract, 1);
        assert_eq!(verify_with(r#","launcher_contract":1"#).unwrap().launcher_contract, 1);
    }

    #[test]
    fn a_newer_contract_is_refused() {
        let error = verify_with(r#","launcher_contract":2"#).unwrap_err();
        assert!(
            matches!(&error, AppError::InvalidPackage(m) if m.contains("newer launcher")),
            "{error}"
        );
    }
}
