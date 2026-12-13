//! The OS and CPU names the engine's assets use (`docs/engine-contract.md`, Assets of a release).

use std::fmt;

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Os {
    Linux,
    Macos,
    Windows,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Arch {
    X86_64,
    Arm64,
}

/// A machine the engine may have a build for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Platform {
    pub os: Os,
    pub arch: Arch,
}

impl Os {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Macos => "macos",
            Self::Windows => "windows",
        }
    }

    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "linux" => Some(Self::Linux),
            "macos" => Some(Self::Macos),
            "windows" => Some(Self::Windows),
            _ => None,
        }
    }
}

impl Arch {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::X86_64 => "x86_64",
            Self::Arm64 => "arm64",
        }
    }

    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "x86_64" => Some(Self::X86_64),
            "arm64" => Some(Self::Arm64),
            _ => None,
        }
    }
}

impl Platform {
    /// The machine the launcher runs on, or `None` for one the engine never targets.
    #[must_use]
    pub fn current() -> Option<Self> {
        let os = match std::env::consts::OS {
            "linux" => Os::Linux,
            "macos" => Os::Macos,
            "windows" => Os::Windows,
            _ => return None,
        };
        let arch = match std::env::consts::ARCH {
            "x86_64" => Arch::X86_64,
            "aarch64" => Arch::Arm64,
            _ => return None,
        };
        Some(Self { os, arch })
    }

    /// The name of this platform's zip for `version`: `aylo-engine-<version>-<os>-<arch>.zip`.
    #[must_use]
    pub fn zip_name(self, version: &str) -> String {
        format!("aylo-engine-{version}-{}-{}.zip", self.os.as_str(), self.arch.as_str())
    }
}

impl fmt::Display for Platform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let os = match self.os {
            Os::Linux => "Linux",
            Os::Macos => "macOS",
            Os::Windows => "Windows",
        };
        let arch = match self.arch {
            Arch::X86_64 => "x86-64",
            Arch::Arm64 => "ARM64",
        };
        write!(f, "{os} {arch}")
    }
}

/// An engine zip name split into its parts, or `None` if it is not one (symbols, checksums, anything else).
#[must_use]
pub fn parse_zip_name(name: &str) -> Option<(String, Platform)> {
    let stem = name.strip_prefix("aylo-engine-")?.strip_suffix(".zip")?;
    if stem.ends_with("-symbols") {
        return None;
    }
    let (rest, arch) = stem.rsplit_once('-')?;
    let (version, os) = rest.rsplit_once('-')?;
    let platform = Platform {
        os: Os::parse(os)?,
        arch: Arch::parse(arch)?,
    };
    (!version.is_empty()).then(|| (version.to_owned(), platform))
}

