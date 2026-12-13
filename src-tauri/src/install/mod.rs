//! Installing engine versions (LCH-07): download, check against `SHA256SUMS`, extract to a temporary folder, check
//! `manifest.json`, then rename into `<engines>/<version>/` (D7). A failed or cancelled install leaves nothing.

pub mod checksums;
pub mod download;
pub mod extract;
pub mod manifest;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::AppError;
use crate::catalog::parse::EngineAsset;
use crate::catalog::platform::Platform;

use download::Progress;

/// Prefix of the temporary folders of installs in progress, next to the engines.
const INSTALLING: &str = ".installing-";
/// Prefix of the folders of engines being removed.
const REMOVING: &str = ".removing-";

/// What an install reports, in order: downloading, verifying, extracting, checking, then done, failed or cancelled.
#[derive(Debug, Clone, Serialize)]
#[serde(
    tag = "event",
    content = "data",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum InstallEvent {
    Downloading {
        received: u64,
        total: u64,
        bytes_per_second: u64,
    },
    /// Checking the download against `SHA256SUMS`.
    Verifying,
    Extracting {
        done: usize,
        total: usize,
    },
    /// Checking every file against `manifest.json`.
    Checking {
        done: usize,
        total: usize,
    },
    Done {
        engine: InstalledEngine,
    },
    Failed {
        error: AppError,
    },
    Cancelled,
}

impl Clone for AppError {
    fn clone(&self) -> Self {
        match self {
            Self::Io(e) => Self::Io(std::io::Error::new(e.kind(), e.to_string())),
            Self::InvalidInput(m) => Self::InvalidInput(m.clone()),
            Self::Offline(m) => Self::Offline(m.clone()),
            Self::RateLimited(m) => Self::RateLimited(m.clone()),
            Self::Http(m) => Self::Http(m.clone()),
            Self::Cancelled => Self::Cancelled,
            Self::Checksum(m) => Self::Checksum(m.clone()),
            Self::InvalidPackage(m) => Self::InvalidPackage(m.clone()),
            Self::NoSpace(m) => Self::NoSpace(m.clone()),
            Self::Conflict(m) => Self::Conflict(m.clone()),
            Self::NotFound(m) => Self::NotFound(m.clone()),
            Self::Internal(m) => Self::Internal(m.clone()),
        }
    }
}

/// An installed engine version, read from its manifest.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InstalledEngine {
    pub version: String,
    pub path: PathBuf,
    pub size_bytes: u64,
    pub platform: String,
    pub arch: String,
    pub commit: Option<String>,
    /// Whether it holds an offline manual (`manual/index.html`).
    pub has_manual: bool,
}

/// The installs in progress, each with its cancel flag. Managed state.
#[derive(Debug, Default)]
pub struct InstallManager {
    jobs: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

/// Removes the job from the manager when the install ends, however it ends.
pub struct JobGuard<'a> {
    manager: &'a InstallManager,
    version: String,
    pub cancel: Arc<AtomicBool>,
}

impl Drop for JobGuard<'_> {
    fn drop(&mut self) {
        if let Ok(mut jobs) = self.manager.jobs.lock() {
            jobs.remove(&self.version);
        }
    }
}

impl InstallManager {
    /// Registers an install of `version`; one at a time per version.
    ///
    /// # Errors
    ///
    /// [`AppError::Conflict`] when `version` is already being installed.
    pub fn begin(&self, version: &str) -> Result<JobGuard<'_>, AppError> {
        let mut jobs = self
            .jobs
            .lock()
            .map_err(|_| AppError::Internal("The install list is unavailable.".into()))?;
        if jobs.contains_key(version) {
            return Err(AppError::Conflict(format!("{version} is already being installed.")));
        }
        let cancel = Arc::new(AtomicBool::new(false));
        jobs.insert(version.to_owned(), cancel.clone());
        Ok(JobGuard {
            manager: self,
            version: version.to_owned(),
            cancel,
        })
    }

    /// Asks the install of `version` to stop; it cleans up after itself.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] when no install of `version` is running.
    pub fn cancel(&self, version: &str) -> Result<(), AppError> {
        let jobs = self
            .jobs
            .lock()
            .map_err(|_| AppError::Internal("The install list is unavailable.".into()))?;
        let flag = jobs
            .get(version)
            .ok_or_else(|| AppError::NotFound(format!("{version} is not being installed.")))?;
        flag.store(true, Ordering::Relaxed);
        Ok(())
    }

    #[must_use]
    pub fn is_installing(&self, version: &str) -> bool {
        self.jobs.lock().is_ok_and(|jobs| jobs.contains_key(version))
    }

    /// The versions being installed, sorted.
    #[must_use]
    pub fn running(&self) -> Vec<String> {
        let mut versions: Vec<String> = self
            .jobs
            .lock()
            .map(|jobs| jobs.keys().cloned().collect())
            .unwrap_or_default();
        versions.sort();
        versions
    }
}

/// The folder of an installed `version`.
#[must_use]
pub fn engine_dir(engines: &Path, version: &str) -> PathBuf {
    engines.join(version)
}

/// Checks a version string before it becomes a folder name.
///
/// # Errors
///
/// [`AppError::InvalidInput`] when it is not SemVer.
pub fn check_version(version: &str) -> Result<(), AppError> {
    semver::Version::parse(version)
        .map(|_| ())
        .map_err(|_| AppError::InvalidInput(format!("{version} is not an engine version.")))
}

/// Free space on the disk holding `path` (or its nearest existing parent).
fn available_space(path: &Path) -> Option<u64> {
    let mut probe = path;
    loop {
        if probe.exists() {
            return fs4::available_space(probe).ok();
        }
        probe = probe.parent()?;
    }
}

/// Refuses to start when the disk holding `dir` has less than `needed` bytes free.
///
/// # Errors
///
/// [`AppError::NoSpace`] with both amounts.
pub fn check_space(dir: &Path, needed: u64, what: &str) -> Result<(), AppError> {
    match available_space(dir) {
        Some(free) if free < needed => Err(AppError::NoSpace(format!(
            "{what} needs about {} free on the disk of {}, which has {}. Free some space, or choose another engines \
             folder in Settings.",
            human_size(needed),
            dir.display(),
            human_size(free)
        ))),
        _ => Ok(()),
    }
}

/// "115 MB".
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["bytes", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} bytes")
    } else {
        format!("{value:.0} {}", UNITS[unit])
    }
}

/// Removes what an interrupted run left: temporary install folders, folders being removed, `.part` downloads.
pub fn clean_leftovers(engines: &Path, downloads: &Path) {
    let remove = |path: &Path| {
        let result = if path.is_dir() {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        };
        match result {
            Ok(()) => tracing::info!(?path, "removed a leftover of an interrupted install"),
            Err(e) => tracing::warn!(?path, "a leftover could not be removed: {e}"),
        }
    };
    for (dir, keep) in [(engines, None), (downloads, Some(".part"))] {
        let Ok(entries) = fs::read_dir(dir) else { continue };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let leftover = match keep {
                None => name.starts_with(INSTALLING) || name.starts_with(REMOVING),
                Some(suffix) => name.ends_with(suffix),
            };
            if leftover {
                remove(&entry.path());
            }
        }
    }
}

/// The size of a folder, links counted as links.
fn dir_size(dir: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(dir) else { return 0 };
    entries
        .flatten()
        .map(|entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => dir_size(&entry.path()),
            Ok(_) => entry.metadata().map_or(0, |m| m.len()),
            Err(_) => 0,
        })
        .sum()
}

/// Reads the installed engine in `dir`.
///
/// # Errors
///
/// [`AppError::InvalidPackage`] when it has no valid manifest.
pub fn read_installed(dir: &Path) -> Result<InstalledEngine, AppError> {
    let manifest = manifest::read(dir)?;
    Ok(InstalledEngine {
        version: manifest.version,
        path: dir.to_path_buf(),
        size_bytes: dir_size(dir),
        platform: manifest.platform,
        arch: manifest.arch,
        commit: manifest.commit,
        has_manual: dir.join("manual").join("index.html").is_file(),
    })
}

/// The engines installed in `engines`, newest first. A folder without a valid manifest is skipped and logged.
#[must_use]
pub fn list_installed(engines: &Path) -> Vec<InstalledEngine> {
    let Ok(entries) = fs::read_dir(engines) else {
        return Vec::new();
    };
    let mut installed: Vec<InstalledEngine> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .filter_map(|entry| match read_installed(&entry.path()) {
            Ok(engine) => Some(engine),
            Err(e) => {
                tracing::warn!(path = ?entry.path(), "not an engine install: {e}");
                None
            }
        })
        .collect();
    installed.sort_by_key(|e| std::cmp::Reverse(semver::Version::parse(&e.version).ok()));
    installed
}

/// Removes an installed engine: renamed aside first, so it is never half there, then deleted.
///
/// # Errors
///
/// [`AppError::NotFound`] when it is not installed, [`AppError::Io`] when it cannot be moved.
pub fn uninstall(engines: &Path, version: &str) -> Result<(), AppError> {
    check_version(version)?;
    let dir = engine_dir(engines, version);
    if !dir.is_dir() {
        return Err(AppError::NotFound(format!("{version} is not installed.")));
    }
    let aside = engines.join(format!("{REMOVING}{version}-{}", std::process::id()));
    fs::rename(&dir, &aside)?;
    if let Err(e) = fs::remove_dir_all(&aside) {
        // It is out of the list already; the next start finishes the job.
        tracing::warn!(?aside, "an uninstalled engine could not be fully deleted: {e}");
    }
    Ok(())
}

/// Everything an install needs, besides the network.
#[derive(Debug, Clone)]
pub struct InstallPlan {
    pub version: String,
    pub asset: EngineAsset,
    pub platform: Platform,
    pub engines: PathBuf,
    pub downloads: PathBuf,
}

impl InstallPlan {
    #[must_use]
    pub fn part_file(&self) -> PathBuf {
        self.downloads.join(format!("{}.part", self.asset.name))
    }

    /// The folder inside the zip: the zip's name without `.zip`.
    #[must_use]
    pub fn root(&self) -> String {
        self.asset.name.trim_end_matches(".zip").to_owned()
    }
}

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

/// Checks a downloaded zip, extracts it, checks its manifest and moves it into place. Blocking: run it off the async
/// runtime. Everything temporary is removed whatever happens; the zip is left to the caller.
///
/// # Errors
///
/// [`AppError::Checksum`], [`AppError::InvalidPackage`], [`AppError::NoSpace`], [`AppError::Conflict`] (installed
/// meanwhile), [`AppError::Cancelled`] or [`AppError::Io`].
pub fn install_from_zip(
    plan: &InstallPlan,
    zip: &Path,
    zip_sha256: &str,
    expected_sha256: &str,
    cancel: &AtomicBool,
    emit: &(dyn Fn(InstallEvent) + Sync),
) -> Result<InstalledEngine, AppError> {
    emit(InstallEvent::Verifying);
    if !zip_sha256.eq_ignore_ascii_case(expected_sha256) {
        return Err(AppError::Checksum(format!(
            "The download of {} does not match its published checksum. It may be damaged: try again.",
            plan.version
        )));
    }
    fs::create_dir_all(&plan.engines)?;
    check_space(
        &plan.engines,
        extract::uncompressed_size(zip)?,
        &format!("Installing {}", plan.version),
    )?;

    let temp = plan.engines.join(format!(
        "{INSTALLING}{}-{}-{}",
        plan.version,
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&temp)?;
    let result = extract_check_and_move(plan, zip, &temp, cancel, emit);
    if let Err(e) = fs::remove_dir_all(&temp)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(?temp, "a temporary install folder could not be removed: {e}");
    }
    result
}

fn extract_check_and_move(
    plan: &InstallPlan,
    zip: &Path,
    temp: &Path,
    cancel: &AtomicBool,
    emit: &(dyn Fn(InstallEvent) + Sync),
) -> Result<InstalledEngine, AppError> {
    let root = plan.root();
    let mut throttle = StepThrottle::default();
    extract::extract(zip, temp, &root, cancel, |done, total| {
        if throttle.ready(done == total) {
            emit(InstallEvent::Extracting { done, total });
        }
    })?;
    let unpacked = temp.join(&root);
    let mut throttle = StepThrottle::default();
    manifest::verify(&unpacked, &plan.version, plan.platform, cancel, |done, total| {
        if throttle.ready(done == total) {
            emit(InstallEvent::Checking { done, total });
        }
    })?;
    if cancel.load(Ordering::Relaxed) {
        return Err(AppError::Cancelled);
    }
    let target = engine_dir(&plan.engines, &plan.version);
    if target.exists() {
        return Err(AppError::Conflict(format!("{} is already installed.", plan.version)));
    }
    fs::rename(&unpacked, &target)?;
    read_installed(&target)
}

/// At most ten reports a second for a step, and always the last one.
#[derive(Default)]
struct StepThrottle(Option<Instant>);

impl StepThrottle {
    fn ready(&mut self, last: bool) -> bool {
        let now = Instant::now();
        if last
            || self
                .0
                .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(100))
        {
            self.0 = Some(now);
            true
        } else {
            false
        }
    }
}

/// Downloads `plan`'s zip with `client`, then installs it. The `.part` file is removed whatever happens.
///
/// # Errors
///
/// See [`install_from_zip`]; also [`AppError::Offline`] or [`AppError::Http`] for the download.
pub async fn install(
    plan: InstallPlan,
    client: &reqwest::Client,
    cancel: Arc<AtomicBool>,
    emit: Arc<dyn Fn(InstallEvent) + Send + Sync>,
) -> Result<InstalledEngine, AppError> {
    check_version(&plan.version)?;
    if engine_dir(&plan.engines, &plan.version).exists() {
        return Err(AppError::Conflict(format!("{} is already installed.", plan.version)));
    }
    // The zip, then about twice its size once extracted.
    check_space(
        &plan.downloads,
        plan.asset.size.saturating_mul(3),
        &format!("Installing {}", plan.version),
    )?;

    let sums = get(client, &plan.asset.checksums_url)
        .await?
        .text()
        .await
        .map_err(offline)?;
    let expected = checksums::expected_sha256(&sums, &plan.asset.name)?;

    let part = plan.part_file();
    let response = get(client, &plan.asset.url).await?;
    let total = response.content_length().unwrap_or(plan.asset.size);
    let progress_emit = emit.clone();
    let sha = download::download_to(response.bytes_stream(), total, &part, &cancel, move |p: Progress| {
        progress_emit(InstallEvent::Downloading {
            received: p.received,
            total: p.total,
            bytes_per_second: p.bytes_per_second,
        });
    })
    .await?;

    let task_part = part.clone();
    let result =
        tokio::task::spawn_blocking(move || install_from_zip(&plan, &task_part, &sha, &expected, &cancel, &*emit))
            .await
            .map_err(|e| AppError::Internal(format!("The install stopped unexpectedly: {e}.")))?;
    let _ = tokio::fs::remove_file(&part).await;
    result
}

async fn get(client: &reqwest::Client, url: &str) -> Result<reqwest::Response, AppError> {
    let response = client.get(url).send().await.map_err(offline)?;
    let status = response.status();
    if status.is_success() {
        Ok(response)
    } else {
        Err(AppError::Http(format!(
            "The download server answered {status} for {url}."
        )))
    }
}

fn offline(e: reqwest::Error) -> AppError {
    if e.is_connect() || e.is_timeout() || e.is_request() {
        AppError::Offline("The engine could not be downloaded: you seem to be offline.".into())
    } else {
        AppError::Http(format!("The engine could not be downloaded: {e}."))
    }
}
