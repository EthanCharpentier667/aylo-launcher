//! Turns the API's releases into engine versions for one machine (`docs/engine-contract.md`).

use semver::Version;
use serde::Serialize;

use super::contract;
use super::github::GithubRelease;
use super::platform::{Platform, parse_zip_name};

/// Stable releases, prereleases (alpha, beta, rc) and the rolling nightly build (D6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Stable,
    Preview,
    Nightly,
}

/// The zip of a version for this machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineAsset {
    pub name: String,
    pub url: String,
    pub size: u64,
    /// The `SHA256SUMS` file of the same release.
    pub checksums_url: String,
}

/// An engine version the launcher can show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineRelease {
    /// SemVer, with the nightly suffix for a nightly: `0.1.0-alpha.1-nightly.bb09878`.
    pub version: String,
    pub channel: Channel,
    /// The tag of the release: `v0.1.0` or `nightly`.
    pub tag: String,
    /// RFC 3339.
    pub published_at: Option<String>,
    /// The release page, for its notes.
    pub notes_url: String,
    /// The zip for this machine, or `None`: then `unavailable` says why.
    pub asset: Option<EngineAsset>,
    pub unavailable: Option<String>,
}

impl EngineRelease {
    /// The parsed version; always valid, since only SemVer versions are kept.
    #[must_use]
    pub fn semver(&self) -> Option<Version> {
        Version::parse(&self.version).ok()
    }
}

/// Why a release was left out. Logged, never shown: a release the launcher cannot read is not one it can install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    pub tag: String,
    pub reason: String,
}

/// The versions of `releases` for `platform` (`None`: a machine the engine never targets), newest first. Drafts,
/// tags that are not SemVer and nightlies without an engine zip are skipped.
#[must_use]
pub fn parse_releases(releases: &[GithubRelease], platform: Option<Platform>) -> (Vec<EngineRelease>, Vec<Skipped>) {
    let mut kept = Vec::new();
    let mut skipped = Vec::new();
    for release in releases {
        match parse_release(release, platform) {
            Ok(engine) => kept.push(engine),
            Err(reason) => skipped.push(Skipped {
                tag: release.tag_name.clone(),
                reason,
            }),
        }
    }
    kept.sort_by_key(|r| std::cmp::Reverse(r.semver()));
    (kept, skipped)
}

fn parse_release(release: &GithubRelease, platform: Option<Platform>) -> Result<EngineRelease, String> {
    if release.draft {
        return Err("a draft is never shown".into());
    }
    let nightly = release.tag_name == "nightly";
    let version = if nightly {
        // The tag stays while the build changes: the version is in the zips' names.
        release
            .assets
            .iter()
            .find_map(|asset| parse_zip_name(&asset.name).map(|(version, _)| version))
            .ok_or("the nightly release has no engine zip")?
    } else {
        release
            .tag_name
            .strip_prefix('v')
            .ok_or("the tag does not start with v")?
            .to_owned()
    };
    let parsed = Version::parse(&version).map_err(|e| format!("{version} is not SemVer: {e}"))?;
    let channel = if nightly {
        Channel::Nightly
    } else if parsed.pre.is_empty() {
        Channel::Stable
    } else {
        Channel::Preview
    };

    let checksums = release.assets.iter().find(|asset| asset.name == "SHA256SUMS");
    let zip = platform.and_then(|p| release.assets.iter().find(|asset| asset.name == p.zip_name(&version)));
    // First of all: what is below reads the release as this launcher knows it.
    let too_new = contract::needs_newer_launcher(contract::of_assets(release.assets.iter().map(|a| a.name.as_str())));
    let (asset, unavailable) = match (platform, zip, checksums) {
        _ if too_new.is_some() => (None, too_new),
        (None, ..) => (
            None,
            Some("The engine has no build for this kind of computer.".to_owned()),
        ),
        (Some(p), None, _) => (None, Some(format!("This version has no build for {p}."))),
        (Some(_), Some(_), None) => (
            None,
            Some("This version has no SHA256SUMS file, so its download cannot be checked.".to_owned()),
        ),
        (Some(_), Some(zip), Some(sums)) => (
            Some(EngineAsset {
                name: zip.name.clone(),
                url: zip.browser_download_url.clone(),
                size: zip.size,
                checksums_url: sums.browser_download_url.clone(),
            }),
            None,
        ),
    };

    Ok(EngineRelease {
        version,
        channel,
        tag: release.tag_name.clone(),
        published_at: release.published_at.clone(),
        notes_url: release.html_url.clone(),
        asset,
        unavailable,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::platform::{Arch, Os};

    const MACOS: Platform = Platform {
        os: Os::Macos,
        arch: Arch::Arm64,
    };
    const LINUX: Platform = Platform {
        os: Os::Linux,
        arch: Arch::X86_64,
    };

    fn fixture(name: &str) -> Vec<GithubRelease> {
        let text = match name {
            "nightly" => include_str!("../../tests/fixtures/releases-nightly.json"),
            "mixed" => include_str!("../../tests/fixtures/releases-mixed.json"),
            _ => include_str!("../../tests/fixtures/releases-preview-only.json"),
        };
        serde_json::from_str(text).unwrap()
    }

    fn versions(releases: &[EngineRelease]) -> Vec<&str> {
        releases.iter().map(|r| r.version.as_str()).collect()
    }

    #[test]
    fn reads_the_recorded_nightly() {
        let (releases, skipped) = parse_releases(&fixture("nightly"), Some(MACOS));
        assert_eq!(skipped, []);
        let nightly = &releases[0];
        assert_eq!(nightly.version, "0.1.0-alpha.1-nightly.bb09878");
        assert_eq!(nightly.channel, Channel::Nightly);
        assert_eq!(nightly.tag, "nightly");
        let asset = nightly.asset.as_ref().unwrap();
        assert_eq!(asset.name, "aylo-engine-0.1.0-alpha.1-nightly.bb09878-macos-arm64.zip");
        assert_eq!(asset.size, 31_639_954);
        assert!(asset.checksums_url.ends_with("/SHA256SUMS"));
    }

    #[test]
    fn sorts_newest_first_by_semver_and_skips_drafts_and_bad_tags() {
        let (releases, skipped) = parse_releases(&fixture("mixed"), Some(LINUX));
        assert_eq!(
            versions(&releases),
            // A nightly of 0.2.0 is a prerelease of it: it sorts before 0.2.0, as SemVer says.
            [
                "0.2.0",
                "0.2.0-rc.1",
                "0.2.0-nightly.1a2b3c4",
                "0.1.0-alpha.10",
                "0.1.0-alpha.9",
                "0.1.0-alpha.8",
                "0.1.0-alpha.7"
            ]
        );
        let skipped_tags: Vec<_> = skipped.iter().map(|s| s.tag.as_str()).collect();
        assert_eq!(skipped_tags, ["v0.3.0", "test-build"]);
    }

    #[test]
    fn alpha_10_comes_after_alpha_9() {
        let (releases, _) = parse_releases(&fixture("mixed"), Some(LINUX));
        let position = |v: &str| releases.iter().position(|r| r.version == v).unwrap();
        assert!(position("0.1.0-alpha.10") < position("0.1.0-alpha.9"), "newest first");
    }

    #[test]
    fn assigns_channels() {
        let (releases, _) = parse_releases(&fixture("mixed"), Some(LINUX));
        let channel = |v: &str| releases.iter().find(|r| r.version == v).unwrap().channel;
        assert_eq!(channel("0.2.0"), Channel::Stable);
        assert_eq!(channel("0.2.0-rc.1"), Channel::Preview);
        assert_eq!(channel("0.1.0-alpha.10"), Channel::Preview);
        assert_eq!(channel("0.2.0-nightly.1a2b3c4"), Channel::Nightly);
    }

    #[test]
    fn keeps_a_release_without_this_platform_with_the_reason() {
        let (releases, _) = parse_releases(&fixture("mixed"), Some(MACOS));
        let alpha8 = releases.iter().find(|r| r.version == "0.1.0-alpha.8").unwrap();
        assert!(alpha8.asset.is_none());
        assert_eq!(
            alpha8.unavailable.as_deref(),
            Some("This version has no build for macOS ARM64.")
        );
    }

    #[test]
    fn a_release_without_checksums_cannot_be_installed() {
        let (releases, _) = parse_releases(&fixture("mixed"), Some(LINUX));
        let alpha7 = releases.iter().find(|r| r.version == "0.1.0-alpha.7").unwrap();
        assert!(alpha7.asset.is_none());
        assert!(alpha7.unavailable.as_deref().unwrap().contains("SHA256SUMS"));
    }

    #[test]
    fn a_release_of_a_newer_contract_cannot_be_installed_and_says_why() {
        let with_contract = |number: u32| {
            let mut releases = fixture("nightly");
            for release in &mut releases {
                let mut asset = release.assets[0].clone();
                asset.name = format!("launcher-contract-{number}.txt");
                release.assets.push(asset);
            }
            parse_releases(&releases, Some(MACOS)).0.remove(0)
        };
        assert!(with_contract(contract::SUPPORTED).asset.is_some());
        let newer = with_contract(contract::SUPPORTED + 1);
        assert_eq!(newer.version, "0.1.0-alpha.1-nightly.bb09878");
        assert!(newer.asset.is_none());
        assert!(newer.unavailable.unwrap().contains("newer launcher"));
    }

    #[test]
    fn never_picks_a_symbols_zip() {
        let (releases, _) = parse_releases(&fixture("mixed"), Some(LINUX));
        for release in &releases {
            if let Some(asset) = &release.asset {
                assert!(!asset.name.contains("symbols"), "{}", asset.name);
            }
        }
    }

    #[test]
    fn an_unknown_machine_sees_every_version_unavailable() {
        let (releases, _) = parse_releases(&fixture("mixed"), None);
        assert!(releases.iter().all(|r| r.asset.is_none() && r.unavailable.is_some()));
    }
}
