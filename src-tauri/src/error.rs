//! The one error type every command returns.

use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

/// An error a command returns. It reaches the frontend as `{ kind, message }`: `kind` is stable and matches
/// `AppErrorKind` in `src/lib/ipc.ts`, `message` is written for the user.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// The file system refused an operation.
    #[error("A file operation failed: {0}")]
    Io(#[from] std::io::Error),
    /// The user gave a value the launcher cannot use: the message says why and what to do.
    #[error("{0}")]
    InvalidInput(String),
    /// The network is unreachable: the message says what could not be done.
    #[error("{0}")]
    Offline(String),
    /// A server refused because of too many requests: the message says when to try again.
    #[error("{0}")]
    RateLimited(String),
    /// A server answered something the launcher cannot use.
    #[error("{0}")]
    Http(String),
    /// The user cancelled the operation; nothing is left behind.
    #[error("Cancelled.")]
    Cancelled,
    /// A download does not match its published checksum.
    #[error("{0}")]
    Checksum(String),
    /// An engine package is not what the contract describes: a path leaving its folder, a wrong manifest, a
    /// missing file.
    #[error("{0}")]
    InvalidPackage(String),
    /// Not enough free disk space: the message says how much is needed and where.
    #[error("{0}")]
    NoSpace(String),
    /// The operation clashes with another one or with the current state: already installed, in use, running.
    #[error("{0}")]
    Conflict(String),
    /// What was asked for does not exist.
    #[error("{0}")]
    NotFound(String),
    /// A bug or an unexpected state: the message says what happened.
    #[error("{0}")]
    Internal(String),
}

impl AppError {
    /// The stable kind the frontend switches on.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Io(_) => "io",
            Self::InvalidInput(_) => "invalid_input",
            Self::Offline(_) => "offline",
            Self::RateLimited(_) => "rate_limited",
            Self::Http(_) => "http",
            Self::Cancelled => "cancelled",
            Self::Checksum(_) => "checksum",
            Self::InvalidPackage(_) => "invalid_package",
            Self::NoSpace(_) => "no_space",
            Self::Conflict(_) => "conflict",
            Self::NotFound(_) => "not_found",
            Self::Internal(_) => "internal",
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("AppError", 2)?;
        state.serialize_field("kind", self.kind())?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialises_as_kind_and_message() {
        let error = AppError::Internal("Something broke.".into());
        let json = serde_json::to_value(&error).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "kind": "internal", "message": "Something broke." })
        );
    }

    #[test]
    fn wraps_io_errors() {
        let error = AppError::from(std::io::Error::new(std::io::ErrorKind::NotFound, "no such file"));
        let json = serde_json::to_value(&error).unwrap();
        assert_eq!(json["kind"], "io");
        assert_eq!(json["message"], "A file operation failed: no such file");
    }
}
