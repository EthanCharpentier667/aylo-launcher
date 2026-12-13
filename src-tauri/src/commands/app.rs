//! Commands about the launcher itself.

use serde::Serialize;

use crate::AppError;

/// The answer of [`ping`].
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Pong {
    /// The launcher's version (D11).
    pub version: String,
}

/// Checks that the backend answers, and returns the launcher's version.
///
/// # Errors
///
/// Never fails; it returns a `Result` like every command.
#[tauri::command]
pub fn ping() -> Result<Pong, AppError> {
    Ok(Pong {
        version: env!("CARGO_PKG_VERSION").to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_returns_the_crate_version() {
        let pong = ping().unwrap();
        assert_eq!(pong.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(
            serde_json::to_value(&pong).unwrap(),
            serde_json::json!({ "version": pong.version })
        );
    }
}
