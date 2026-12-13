//! Engine releases (LCH-06): the GitHub Releases API of the engine (D5), parsed for this machine, cached on disk with
//! its ETag, refreshed at most every 10 minutes, and served from the cache when offline.

pub mod github;
pub mod parse;
pub mod platform;

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::StatusCode;
use reqwest::header::{ACCEPT, ETAG, IF_NONE_MATCH};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::AppError;
use crate::fsx::write_atomic;
use crate::settings::Channels;

use github::{GithubRelease, RELEASES_URL};
use parse::{Channel, EngineRelease, parse_releases};
use platform::Platform;

/// How long a fetched catalog is used before asking GitHub again. The anonymous limit is 60 requests an hour.
pub const MAX_AGE: Duration = Duration::from_mins(10);

const CACHE_VERSION: u32 = 1;

/// The catalog as saved on disk: the API's answer, so a newer launcher can parse it again.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CacheFile {
    pub version: u32,
    pub etag: Option<String>,
    /// Milliseconds since the Unix epoch.
    pub fetched_at: u64,
    pub releases: Vec<GithubRelease>,
}

/// What asking GitHub gave.
#[derive(Debug)]
pub enum FetchOutcome {
    Fresh {
        etag: Option<String>,
        releases: Vec<GithubRelease>,
    },
    NotModified,
    Failed(AppError),
}

/// What `get_catalog` returns.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    /// The versions of the enabled channels, newest first.
    pub releases: Vec<EngineRelease>,
    /// When the list was fetched, in milliseconds since the Unix epoch.
    pub fetched_at: u64,
    /// True when the list comes from the cache because GitHub could not be asked.
    pub stale: bool,
    /// Why the list is stale.
    pub problem: Option<AppError>,
    /// This machine, or `None` if the engine never targets it.
    pub platform: Option<Platform>,
    /// Whether the engine has a stable release yet; until it does, Preview is always shown (D6).
    pub has_stable: bool,
}

#[must_use]
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// Whether to ask GitHub: when forced, without a cache, or when the cache is older than [`MAX_AGE`].
#[must_use]
pub fn should_fetch(cache: Option<&CacheFile>, now: u64, force: bool) -> bool {
    let max_age = u64::try_from(MAX_AGE.as_millis()).unwrap_or(u64::MAX);
    force || cache.is_none_or(|c| now.saturating_sub(c.fetched_at) >= max_age || c.fetched_at > now)
}

/// The cache to use after `outcome`, whether to save it, and the problem that made it stale.
///
/// # Errors
///
/// The fetch's error, when there is no cache to fall back on.
pub fn settle(cache: Option<CacheFile>, outcome: FetchOutcome, now: u64) -> Result<Settled, AppError> {
    match (outcome, cache) {
        (FetchOutcome::Fresh { etag, releases }, _) => Ok(Settled {
            cache: CacheFile {
                version: CACHE_VERSION,
                etag,
                fetched_at: now,
                releases,
            },
            save: true,
            problem: None,
        }),
        (FetchOutcome::NotModified, Some(cache)) => Ok(Settled {
            cache: CacheFile {
                fetched_at: now,
                ..cache
            },
            save: true,
            problem: None,
        }),
        (FetchOutcome::NotModified, None) => Err(AppError::Http(
            "GitHub said the list had not changed, but there is no saved list.".into(),
        )),
        (FetchOutcome::Failed(error), Some(cache)) => Ok(Settled {
            cache,
            save: false,
            problem: Some(error),
        }),
        (FetchOutcome::Failed(error), None) => Err(error),
    }
}

#[derive(Debug)]
pub struct Settled {
    pub cache: CacheFile,
    pub save: bool,
    pub problem: Option<AppError>,
}

/// The versions to show: Stable always, Preview when enabled or while there is no stable release, Nightly when
/// enabled.
#[must_use]
pub fn build_catalog(settled: Settled, platform: Option<Platform>, channels: Channels) -> Catalog {
    let (releases, skipped) = parse_releases(&settled.cache.releases, platform);
    for skip in &skipped {
        tracing::debug!(tag = skip.tag, reason = skip.reason, "release skipped");
    }
    let has_stable = releases.iter().any(|r| r.channel == Channel::Stable);
    let releases = releases
        .into_iter()
        .filter(|r| match r.channel {
            Channel::Stable => true,
            Channel::Preview => channels.preview || !has_stable,
            Channel::Nightly => channels.nightly,
        })
        .collect();
    Catalog {
        releases,
        fetched_at: settled.cache.fetched_at,
        stale: settled.problem.is_some(),
        problem: settled.problem,
        platform,
        has_stable,
    }
}

/// Reads the saved catalog; an unreadable one is ignored (and refetched).
#[must_use]
pub fn load_cache(path: &Path) -> Option<CacheFile> {
    let text = std::fs::read_to_string(path).ok()?;
    match serde_json::from_str::<CacheFile>(&text) {
        Ok(cache) if cache.version == CACHE_VERSION => Some(cache),
        Ok(_) => None,
        Err(e) => {
            tracing::warn!("the saved engine list is unreadable and will be fetched again: {e}");
            None
        }
    }
}

/// Saves the catalog atomically.
///
/// # Errors
///
/// When the cache folder cannot be written to.
pub fn save_cache(path: &Path, cache: &CacheFile) -> Result<(), AppError> {
    let json = serde_json::to_vec(cache).map_err(|e| AppError::Internal(e.to_string()))?;
    write_atomic(path, &json)
}

/// Asks GitHub for the engine's releases, with the ETag of the saved list.
pub async fn fetch(client: &reqwest::Client, etag: Option<&str>) -> FetchOutcome {
    let mut request = client
        .get(RELEASES_URL)
        .header(ACCEPT, "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28");
    if let Some(etag) = etag {
        request = request.header(IF_NONE_MATCH, etag);
    }
    let response = match request.send().await {
        Ok(response) => response,
        Err(e) if e.is_connect() || e.is_timeout() || e.is_request() => {
            return FetchOutcome::Failed(AppError::Offline(
                "The engine versions could not be fetched: you seem to be offline.".into(),
            ));
        }
        Err(e) => {
            return FetchOutcome::Failed(AppError::Http(format!(
                "The engine versions could not be fetched: {e}."
            )));
        }
    };
    let status = response.status();
    let header = |name: &str| {
        response
            .headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned)
    };
    if status == StatusCode::NOT_MODIFIED {
        return FetchOutcome::NotModified;
    }
    if status == StatusCode::TOO_MANY_REQUESTS
        || (status == StatusCode::FORBIDDEN && header("x-ratelimit-remaining").as_deref() == Some("0"))
    {
        let reset = header("x-ratelimit-reset").and_then(|v| v.parse::<u64>().ok());
        return FetchOutcome::Failed(AppError::RateLimited(rate_limit_message(reset, now_ms() / 1000)));
    }
    if !status.is_success() {
        return FetchOutcome::Failed(AppError::Http(format!(
            "GitHub answered {status} when asked for the engine versions."
        )));
    }
    let etag = response
        .headers()
        .get(ETAG)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    match response.json::<Vec<GithubRelease>>().await {
        Ok(releases) => FetchOutcome::Fresh { etag, releases },
        Err(e) => FetchOutcome::Failed(AppError::Http(format!(
            "GitHub's list of engine versions could not be read: {e}."
        ))),
    }
}

/// "GitHub limits how often … Try again in about 12 minutes."
#[must_use]
pub fn rate_limit_message(reset: Option<u64>, now_secs: u64) -> String {
    let when = match reset {
        Some(reset) if reset > now_secs => {
            let minutes = (reset - now_secs).div_ceil(60);
            if minutes <= 1 {
                "in a minute".to_owned()
            } else {
                format!("in about {minutes} minutes")
            }
        }
        _ => "in a few minutes".to_owned(),
    };
    format!("GitHub limits how often the engine versions can be checked. Try again {when}.")
}

/// The catalog's HTTP client, the path of its cache, and a lock so two refreshes never run at once. Managed state.
pub struct CatalogService {
    client: reqwest::Client,
    cache_path: PathBuf,
    lock: Mutex<()>,
}

impl CatalogService {
    /// # Errors
    ///
    /// When the HTTP client cannot be built (no TLS roots on this machine).
    pub fn new(cache_dir: &Path) -> Result<Self, AppError> {
        let client = reqwest::Client::builder()
            .user_agent(concat!("AYLO-Launcher/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| AppError::Internal(format!("The HTTP client could not start: {e}.")))?;
        Ok(Self {
            client,
            cache_path: cache_dir.join("catalog.json"),
            lock: Mutex::new(()),
        })
    }

    #[must_use]
    pub fn client(&self) -> &reqwest::Client {
        &self.client
    }

    /// The catalog for this machine and `channels`, fetched again if the cache is old or `force` is set.
    ///
    /// # Errors
    ///
    /// When GitHub cannot be asked and there is no saved list.
    pub async fn get(&self, force: bool, channels: Channels) -> Result<Catalog, AppError> {
        let _guard = self.lock.lock().await;
        let cache = load_cache(&self.cache_path);
        let now = now_ms();
        let settled = if should_fetch(cache.as_ref(), now, force) {
            let outcome = fetch(&self.client, cache.as_ref().and_then(|c| c.etag.as_deref())).await;
            if let FetchOutcome::Failed(e) = &outcome {
                tracing::warn!(kind = e.kind(), "the engine list could not be fetched: {e}");
            }
            settle(cache, outcome, now)?
        } else {
            Settled {
                cache: cache.ok_or_else(|| AppError::Internal("The saved list vanished.".into()))?,
                save: false,
                problem: None,
            }
        };
        if settled.save
            && let Err(e) = save_cache(&self.cache_path, &settled.cache)
        {
            tracing::warn!("the engine list could not be saved: {e}");
        }
        Ok(build_catalog(settled, Platform::current(), channels))
    }
}

