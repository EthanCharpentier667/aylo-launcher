//! Turns the API's releases into engine versions for one machine (`docs/engine-contract.md`).

use semver::Version;
use serde::Serialize;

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
    let (asset, unavailable) = match (platform, zip, checksums) {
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

