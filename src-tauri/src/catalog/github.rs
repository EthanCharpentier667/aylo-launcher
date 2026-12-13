//! The part of the GitHub Releases API the launcher reads (`docs/engine-contract.md`, Releases).

use serde::{Deserialize, Serialize};

pub const RELEASES_URL: &str = "https://api.github.com/repos/EthanCharpentier667/Aylo-Engine/releases?per_page=100";

/// A release as the API returns it; only the fields the launcher uses.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct GithubRelease {
    pub tag_name: String,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub prerelease: bool,
    pub published_at: Option<String>,
    pub html_url: String,
    #[serde(default)]
    pub assets: Vec<GithubAsset>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct GithubAsset {
    pub name: String,
    pub size: u64,
    pub browser_download_url: String,
}
