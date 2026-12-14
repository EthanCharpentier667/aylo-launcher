//! The OS and CPU names the engine's assets use (`docs/engine-contract.md`, Assets of a release).

use std::fmt;
use std::process::Command;
use std::sync::OnceLock;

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

/// The CPU of the machine: the one the launcher was built for, except for an Intel build that macOS runs on Apple
/// silicon through Rosetta, where the machine is ARM64 and its engine builds are the ones to use.
fn host_arch(built_for: &str, translated: bool) -> Option<Arch> {
    match built_for {
        "x86_64" if translated => Some(Arch::Arm64),
        "x86_64" => Some(Arch::X86_64),
        "aarch64" => Some(Arch::Arm64),
        _ => None,
    }
}

/// Whether macOS runs this process through Rosetta (`sysctl.proc_translated` is 1). Asked once per run.
fn translated_by_rosetta() -> bool {
    static TRANSLATED: OnceLock<bool> = OnceLock::new();
    *TRANSLATED.get_or_init(|| {
        cfg!(all(target_os = "macos", target_arch = "x86_64"))
            && Command::new("sysctl")
                .args(["-n", "sysctl.proc_translated"])
                .output()
                .is_ok_and(|out| out.status.success() && out.stdout.trim_ascii() == b"1")
    })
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
        let arch = host_arch(std::env::consts::ARCH, os == Os::Macos && translated_by_rosetta())?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_intel_build_under_rosetta_uses_the_arm64_engine() {
        assert_eq!(host_arch("x86_64", true), Some(Arch::Arm64));
        assert_eq!(host_arch("x86_64", false), Some(Arch::X86_64));
        assert_eq!(host_arch("aarch64", false), Some(Arch::Arm64));
        assert_eq!(host_arch("riscv64", false), None);
    }

    #[test]
    fn the_current_platform_is_known_on_the_supported_targets() {
        if cfg!(any(target_os = "linux", target_os = "macos", target_os = "windows"))
            && cfg!(any(target_arch = "x86_64", target_arch = "aarch64"))
        {
            assert!(Platform::current().is_some());
        }
    }

    #[test]
    fn zip_names_round_trip() {
        let platform = Platform {
            os: Os::Macos,
            arch: Arch::Arm64,
        };
        let name = platform.zip_name("0.1.0-alpha.1-nightly.bb09878");
        assert_eq!(name, "aylo-engine-0.1.0-alpha.1-nightly.bb09878-macos-arm64.zip");
        assert_eq!(
            parse_zip_name(&name),
            Some(("0.1.0-alpha.1-nightly.bb09878".into(), platform))
        );
    }

    #[test]
    fn other_files_are_not_engine_zips() {
        for name in [
            "aylo-engine-0.1.0-linux-x86_64-symbols.zip",
            "SHA256SUMS",
            "aylo-engine-0.1.0-beos-x86_64.zip",
            "aylo-engine-0.1.0-linux-riscv.zip",
            "aylo-engine--linux-x86_64.zip",
            "other-0.1.0-linux-x86_64.zip",
        ] {
            assert_eq!(parse_zip_name(name), None, "{name}");
        }
    }

    #[test]
    fn displays_for_people() {
        assert_eq!(
            Platform {
                os: Os::Windows,
                arch: Arch::X86_64
            }
            .to_string(),
            "Windows x86-64"
        );
    }
}
