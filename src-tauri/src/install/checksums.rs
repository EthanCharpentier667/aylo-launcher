//! SHA-256: hashing files and reading `SHA256SUMS` (`docs/engine-contract.md`, Assets of a release).

use std::fs::File;
use std::io::Read;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::AppError;

/// Lower-case hexadecimal.
#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

/// The SHA-256 of `bytes`, in hexadecimal.
#[must_use]
pub fn sha256_hex(hasher: Sha256) -> String {
    hex(&hasher.finalize())
}

/// The SHA-256 of a file, read in blocks. Follows symbolic links.
///
/// # Errors
///
/// When the file cannot be read.
pub fn sha256_file(path: &Path) -> Result<String, AppError> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 256 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(sha256_hex(hasher))
}

/// The checksum of `file_name` in a `SHA256SUMS` file: lines of `<sha256>  <file name>`, as `sha256sum` writes them
/// (a `*` before the name marks binary mode).
///
/// # Errors
///
/// [`AppError::Checksum`] when the file has no valid line for `file_name`.
pub fn expected_sha256(sums: &str, file_name: &str) -> Result<String, AppError> {
    sums.lines()
        .find_map(|line| {
            let (hash, name) = line.trim_end().split_once(char::is_whitespace)?;
            let name = name.trim_start().trim_start_matches('*');
            (name == file_name && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
                .then(|| hash.to_ascii_lowercase())
        })
        .ok_or_else(|| AppError::Checksum(format!("SHA256SUMS has no checksum for {file_name}.")))
}
