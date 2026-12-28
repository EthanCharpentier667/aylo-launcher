//! Installing engine versions (LCH-07): download, check against `SHA256SUMS`, extract to a temporary folder, check
//! `manifest.json`, then rename into `<engines>/<version>/` (D7). A failed or cancelled install leaves nothing.

pub mod checksums;
pub mod download;
pub mod extract;
pub mod manifest;
pub mod relocate;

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

/// The folder of `version` when it is installed: it has a readable manifest.
///
/// # Errors
///
/// [`AppError::InvalidInput`] for a version that is not SemVer, [`AppError::NotFound`] when it is not installed.
pub fn installed_dir(engines: &Path, version: &str) -> Result<PathBuf, AppError> {
    check_version(version)?;
    let dir = engine_dir(engines, version);
    manifest::read(&dir)
        .map(|_| dir)
        .map_err(|_| AppError::NotFound(format!("Engine {version} is not installed. Install it from Installs.")))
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

/// Whether the engine `version` is older than `than`, as SemVer orders them; false when one of them is not SemVer.
#[must_use]
pub fn is_older(version: &str, than: &str) -> bool {
    match (semver::Version::parse(version), semver::Version::parse(than)) {
        (Ok(version), Ok(than)) => version < than,
        _ => false,
    }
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

#[cfg(test)]
pub(crate) mod tests {
    use std::io::Write;

    use sha2::{Digest, Sha256};
    use zip::write::SimpleFileOptions;

    use super::*;
    use crate::catalog::platform::{Arch, Os};

    pub const VERSION: &str = "0.1.0-alpha.1";
    pub const PLATFORM: Platform = Platform {
        os: Os::Linux,
        arch: Arch::X86_64,
    };

    pub fn sha(bytes: &[u8]) -> String {
        checksums::hex(&Sha256::digest(bytes))
    }

    pub fn root() -> String {
        format!("aylo-engine-{VERSION}-linux-x86_64")
    }

    /// One entry of a test zip.
    pub enum Entry<'a> {
        File(&'a str, &'a [u8], u32),
        Dir(&'a str),
        Link(&'a str, &'a str),
    }

    /// The files of a small but valid engine, and its manifest listing them.
    pub fn engine_entries(manifest_version: &str) -> (Vec<(String, Vec<u8>, u32)>, String) {
        let r = root();
        let files: Vec<(String, Vec<u8>, u32)> = vec![
            (
                format!("{r}/runtime/aylo-runtime"),
                b"#!/bin/sh\necho runtime\n".to_vec(),
                0o755,
            ),
            (
                format!("{r}/editor/aylo-editor"),
                b"#!/bin/sh\necho editor\n".to_vec(),
                0o755,
            ),
            (format!("{r}/runtime/lib/libaylo.so.2"), b"library".to_vec(), 0o644),
            (
                format!("{r}/templates/game/project.luau"),
                b"return {}\n".to_vec(),
                0o644,
            ),
            (format!("{r}/VERSION"), manifest_version.as_bytes().to_vec(), 0o644),
        ];
        let listed: Vec<String> = files
            .iter()
            .map(|(path, bytes, _)| {
                format!(
                    r#"{{ "path": "{}", "sha256": "{}" }}"#,
                    path.strip_prefix(&format!("{r}/")).unwrap(),
                    sha(bytes)
                )
            })
            .collect();
        let manifest = format!(
            r#"{{ "name": "aylo-engine", "version": "{manifest_version}", "base_version": "{manifest_version}",
                "commit": "bb098787", "platform": "linux", "arch": "x86_64", "files": [{}] }}"#,
            listed.join(", ")
        );
        (files, manifest)
    }

    pub fn write_zip(path: &Path, entries: &[Entry<'_>]) -> String {
        let mut writer = zip::ZipWriter::new(fs::File::create(path).unwrap());
        for entry in entries {
            match entry {
                Entry::File(name, bytes, mode) => {
                    writer
                        .start_file(*name, SimpleFileOptions::default().unix_permissions(*mode))
                        .unwrap();
                    writer.write_all(bytes).unwrap();
                }
                Entry::Dir(name) => writer.add_directory(*name, SimpleFileOptions::default()).unwrap(),
                Entry::Link(name, target) => {
                    writer
                        .add_symlink(*name, *target, SimpleFileOptions::default())
                        .unwrap();
                }
            }
        }
        writer.finish().unwrap();
        sha(&fs::read(path).unwrap())
    }

    /// A valid engine zip, with a link `runtime/lib/libaylo.so -> libaylo.so.2` on Unix (the Windows zips have no
    /// links, which Windows refuses), plus `extra` entries.
    pub fn engine_zip(path: &Path, manifest_version: &str, skip_file: bool, extra: &[Entry<'_>]) -> String {
        let r = root();
        let (files, manifest) = engine_entries(manifest_version);
        let manifest_name = format!("{r}/manifest.json");
        let link_name = format!("{r}/runtime/lib/libaylo.so");
        let tools = format!("{r}/tools/");
        let mut entries: Vec<Entry<'_>> = vec![Entry::Dir(&tools)];
        entries.extend(
            files
                .iter()
                .skip(usize::from(skip_file))
                .map(|(name, bytes, mode)| Entry::File(name, bytes, *mode)),
        );
        entries.push(Entry::File(&manifest_name, manifest.as_bytes(), 0o644));
        if cfg!(unix) {
            entries.push(Entry::Link(&link_name, "libaylo.so.2"));
        }
        for e in extra {
            entries.push(match e {
                Entry::File(a, b, c) => Entry::File(a, b, *c),
                Entry::Dir(a) => Entry::Dir(a),
                Entry::Link(a, b) => Entry::Link(a, b),
            });
        }
        write_zip(path, &entries)
    }

    pub struct Setup {
        pub dir: tempfile::TempDir,
        pub plan: InstallPlan,
    }

    pub fn setup() -> Setup {
        let dir = tempfile::tempdir().unwrap();
        let plan = InstallPlan {
            version: VERSION.into(),
            asset: EngineAsset {
                name: format!("{}.zip", root()),
                url: "https://example.invalid/engine.zip".into(),
                size: 1,
                checksums_url: "https://example.invalid/SHA256SUMS".into(),
            },
            platform: PLATFORM,
            engines: dir.path().join("engines"),
            downloads: dir.path().join("downloads"),
        };
        Setup { dir, plan }
    }

    fn nothing_left(setup: &Setup) {
        let names: Vec<String> = fs::read_dir(&setup.plan.engines)
            .map(|entries| {
                entries
                    .flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(names, Vec::<String>::new(), "the engines folder is left empty");
    }

    fn run(
        setup: &Setup,
        zip: &Path,
        sha: &str,
        expected: &str,
        cancel: &AtomicBool,
    ) -> Result<InstalledEngine, AppError> {
        install_from_zip(&setup.plan, zip, sha, expected, cancel, &|_| {})
    }

    #[test]
    fn an_older_engine_is_told_as_semver_orders_them() {
        assert!(is_older("0.1.0-alpha.9", "0.1.0-alpha.10"));
        assert!(is_older("0.2.2-alpha.1", "0.2.2-alpha.1-nightly.1a2b3c4"));
        assert!(!is_older("0.2.2", "0.2.2-alpha.1"));
        assert!(!is_older("0.2.2", "0.2.2"));
        assert!(!is_older("0.1.0", "mine"));
    }

    #[test]
    fn installs_a_valid_engine() {
        let setup = setup();
        let zip = setup.dir.path().join("engine.zip");
        let sha = engine_zip(&zip, VERSION, false, &[]);
        let events = Mutex::new(Vec::new());

        let engine = install_from_zip(&setup.plan, &zip, &sha, &sha, &AtomicBool::new(false), &|e| {
            events.lock().unwrap().push(e);
        })
        .unwrap();

        let target = setup.plan.engines.join(VERSION);
        assert_eq!(engine.version, VERSION);
        assert_eq!(engine.path, target);
        assert_eq!(engine.commit.as_deref(), Some("bb098787"));
        assert!(engine.size_bytes > 0);
        assert!(target.join("runtime").join("aylo-runtime").is_file());
        let leftovers: Vec<_> = fs::read_dir(&setup.plan.engines).unwrap().flatten().collect();
        assert_eq!(leftovers.len(), 1, "only the installed version remains");

        let events = events.into_inner().unwrap();
        assert!(matches!(events.first(), Some(InstallEvent::Verifying)));
        assert!(
            events
                .iter()
                .any(|e| matches!(e, InstallEvent::Extracting { done, total } if done == total))
        );
        assert!(
            events
                .iter()
                .any(|e| matches!(e, InstallEvent::Checking { done: 5, total: 5 }))
        );
    }

    #[cfg(unix)]
    #[test]
    fn keeps_unix_modes_and_symbolic_links() {
        use std::os::unix::fs::PermissionsExt;
        let setup = setup();
        let zip = setup.dir.path().join("engine.zip");
        let sha = engine_zip(&zip, VERSION, false, &[]);
        run(&setup, &zip, &sha, &sha, &AtomicBool::new(false)).unwrap();

        let target = setup.plan.engines.join(VERSION);
        let mode = fs::metadata(target.join("runtime").join("aylo-runtime"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o755);
        let link = target.join("runtime").join("lib").join("libaylo.so");
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        assert_eq!(fs::read_link(&link).unwrap(), Path::new("libaylo.so.2"));
        assert_eq!(fs::read(&link).unwrap(), b"library");
    }

    #[test]
    fn refuses_a_wrong_checksum_and_leaves_nothing() {
        let setup = setup();
        let zip = setup.dir.path().join("engine.zip");
        let sha = engine_zip(&zip, VERSION, false, &[]);
        let error = run(&setup, &zip, &sha, &"0".repeat(64), &AtomicBool::new(false)).unwrap_err();
        assert_eq!(error.kind(), "checksum");
        assert!(!setup.plan.engines.join(VERSION).exists());
    }

    #[test]
    fn refuses_a_zip_slip_and_leaves_nothing() {
        let setup = setup();
        let zip = setup.dir.path().join("engine.zip");
        let evil = format!("{}/../../evil.sh", root());
        let sha = engine_zip(&zip, VERSION, false, &[Entry::File(&evil, b"rm -rf ~", 0o755)]);
        let error = run(&setup, &zip, &sha, &sha, &AtomicBool::new(false)).unwrap_err();
        assert_eq!(error.kind(), "invalid_package");
        assert!(!setup.dir.path().join("evil.sh").exists());
        nothing_left(&setup);
    }

    #[test]
    fn refuses_an_entry_outside_the_engine_folder() {
        let setup = setup();
        let zip = setup.dir.path().join("engine.zip");
        let sha = engine_zip(&zip, VERSION, false, &[Entry::File("stray.txt", b"x", 0o644)]);
        assert_eq!(
            run(&setup, &zip, &sha, &sha, &AtomicBool::new(false))
                .unwrap_err()
                .kind(),
            "invalid_package"
        );
        nothing_left(&setup);
    }

    #[cfg(unix)]
    #[test]
    fn refuses_a_link_leaving_the_engine_folder() {
        let setup = setup();
        let zip = setup.dir.path().join("engine.zip");
        let link = format!("{}/runtime/escape", root());
        let sha = engine_zip(&zip, VERSION, false, &[Entry::Link(&link, "../../../etc/passwd")]);
        let error = run(&setup, &zip, &sha, &sha, &AtomicBool::new(false)).unwrap_err();
        assert_eq!(error.kind(), "invalid_package");
        nothing_left(&setup);
    }

    #[cfg(not(unix))]
    #[test]
    fn refuses_links_where_they_cannot_be_made() {
        let setup = setup();
        let zip = setup.dir.path().join("engine.zip");
        let link = format!("{}/runtime/lib/libaylo.so", root());
        let sha = engine_zip(&zip, VERSION, false, &[Entry::Link(&link, "libaylo.so.2")]);
        let error = run(&setup, &zip, &sha, &sha, &AtomicBool::new(false)).unwrap_err();
        assert_eq!(error.kind(), "invalid_package");
        nothing_left(&setup);
    }

    #[test]
    fn refuses_an_engine_missing_a_file_of_its_manifest() {
        let setup = setup();
        let zip = setup.dir.path().join("engine.zip");
        let sha = engine_zip(&zip, VERSION, true, &[]);
        let error = run(&setup, &zip, &sha, &sha, &AtomicBool::new(false)).unwrap_err();
        assert_eq!(error.kind(), "invalid_package");
        assert!(error.to_string().contains("runtime/aylo-runtime"), "{error}");
        nothing_left(&setup);
    }

    #[test]
    fn refuses_a_damaged_file() {
        let setup = setup();
        let zip = setup.dir.path().join("engine.zip");
        let r = root();
        let (files, manifest) = engine_entries(VERSION);
        let manifest_name = format!("{r}/manifest.json");
        let mut entries: Vec<Entry<'_>> = files
            .iter()
            .map(|(name, bytes, mode)| {
                if name.ends_with("VERSION") {
                    Entry::File(name, b"tampered", *mode)
                } else {
                    Entry::File(name, bytes, *mode)
                }
            })
            .collect();
        entries.push(Entry::File(&manifest_name, manifest.as_bytes(), 0o644));
        let sha = write_zip(&zip, &entries);
        assert_eq!(
            run(&setup, &zip, &sha, &sha, &AtomicBool::new(false))
                .unwrap_err()
                .kind(),
            "checksum"
        );
        nothing_left(&setup);
    }

    #[test]
    fn refuses_a_manifest_of_another_version() {
        let setup = setup();
        let zip = setup.dir.path().join("engine.zip");
        let sha = engine_zip(&zip, "0.9.0", false, &[]);
        let error = run(&setup, &zip, &sha, &sha, &AtomicBool::new(false)).unwrap_err();
        assert!(error.to_string().contains("version 0.9.0"), "{error}");
        nothing_left(&setup);
    }

    #[test]
    fn cancel_mid_extract_leaves_nothing() {
        let setup = setup();
        let zip = setup.dir.path().join("engine.zip");
        let sha = engine_zip(&zip, VERSION, false, &[]);
        let cancel = AtomicBool::new(false);
        let result = install_from_zip(&setup.plan, &zip, &sha, &sha, &cancel, &|event| {
            if matches!(event, InstallEvent::Extracting { .. }) {
                cancel.store(true, Ordering::Relaxed);
            }
        });
        assert_eq!(result.unwrap_err().kind(), "cancelled");
        nothing_left(&setup);
    }

    #[test]
    fn refuses_to_install_twice() {
        let setup = setup();
        let zip = setup.dir.path().join("engine.zip");
        let sha = engine_zip(&zip, VERSION, false, &[]);
        run(&setup, &zip, &sha, &sha, &AtomicBool::new(false)).unwrap();
        assert_eq!(
            run(&setup, &zip, &sha, &sha, &AtomicBool::new(false))
                .unwrap_err()
                .kind(),
            "conflict"
        );
    }

    #[test]
    fn lists_and_uninstalls_engines() {
        let setup = setup();
        let zip = setup.dir.path().join("engine.zip");
        let sha = engine_zip(&zip, VERSION, false, &[]);
        run(&setup, &zip, &sha, &sha, &AtomicBool::new(false)).unwrap();
        fs::create_dir_all(setup.plan.engines.join("not-an-engine")).unwrap();
        fs::create_dir_all(setup.plan.engines.join(".installing-x")).unwrap();

        let listed = list_installed(&setup.plan.engines);
        assert_eq!(listed.iter().map(|e| e.version.as_str()).collect::<Vec<_>>(), [VERSION]);
        assert_eq!(
            installed_dir(&setup.plan.engines, VERSION).unwrap(),
            engine_dir(&setup.plan.engines, VERSION)
        );

        uninstall(&setup.plan.engines, VERSION).unwrap();
        assert_eq!(list_installed(&setup.plan.engines), []);
        assert_eq!(
            installed_dir(&setup.plan.engines, VERSION).unwrap_err().kind(),
            "not_found"
        );
        assert_eq!(
            installed_dir(&setup.plan.engines, "latest").unwrap_err().kind(),
            "invalid_input"
        );
        assert_eq!(uninstall(&setup.plan.engines, VERSION).unwrap_err().kind(), "not_found");
        assert_eq!(
            uninstall(&setup.plan.engines, "../x").unwrap_err().kind(),
            "invalid_input"
        );
    }

    #[test]
    fn the_next_start_cleans_an_interrupted_install() {
        let setup = setup();
        let engines = &setup.plan.engines;
        let downloads = &setup.plan.downloads;
        fs::create_dir_all(engines.join(".installing-0.1.0-123-0").join("deep")).unwrap();
        fs::create_dir_all(engines.join(".removing-0.0.9-123")).unwrap();
        fs::create_dir_all(engines.join("0.1.0")).unwrap();
        fs::create_dir_all(downloads).unwrap();
        fs::write(downloads.join("aylo-engine-0.1.0-linux-x86_64.zip.part"), b"half").unwrap();
        fs::write(downloads.join("keep.txt"), b"x").unwrap();

        clean_leftovers(engines, downloads);

        let left = |dir: &Path| {
            let mut names: Vec<String> = fs::read_dir(dir)
                .unwrap()
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names
        };
        assert_eq!(left(engines), ["0.1.0"]);
        assert_eq!(left(downloads), ["keep.txt"]);
    }

    #[test]
    fn one_install_per_version_at_a_time() {
        let manager = InstallManager::default();
        let first = manager.begin("0.1.0").unwrap();
        assert_eq!(manager.begin("0.1.0").err().map(|e| e.kind()), Some("conflict"));
        let _other = manager.begin("0.2.0").unwrap();
        assert_eq!(manager.running(), ["0.1.0", "0.2.0"]);

        manager.cancel("0.1.0").unwrap();
        assert!(first.cancel.load(Ordering::Relaxed));
        drop(first);
        assert!(!manager.is_installing("0.1.0"));
        assert_eq!(manager.cancel("0.1.0").unwrap_err().kind(), "not_found");
    }

    /// Downloads and installs the newest real engine for this machine. Not run by default (no network in tests):
    /// `cargo test installs_the_real_engine -- --ignored`.
    #[test]
    #[ignore = "uses the network and downloads an engine"]
    fn installs_the_real_engine() {
        use crate::catalog::CatalogService;
        use crate::settings::Channels;

        let dir = tempfile::tempdir().unwrap();
        let service = CatalogService::new(dir.path()).unwrap();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        let catalog = runtime
            .block_on(service.get(
                true,
                Channels {
                    preview: true,
                    nightly: true,
                },
            ))
            .unwrap();
        let release = catalog
            .releases
            .into_iter()
            .find(|r| r.asset.is_some())
            .expect("a version for this machine");
        let plan = InstallPlan {
            version: release.version.clone(),
            asset: release.asset.unwrap(),
            platform: Platform::current().unwrap(),
            engines: dir.path().join("engines"),
            downloads: dir.path().join("downloads"),
        };
        let events = Arc::new(Mutex::new(Vec::new()));
        let sink = events.clone();
        let engine = runtime
            .block_on(install(
                plan,
                service.client(),
                Arc::new(AtomicBool::new(false)),
                Arc::new(move |e| sink.lock().unwrap().push(e)),
            ))
            .unwrap();

        assert_eq!(engine.version, release.version);
        let exe = if cfg!(windows) {
            "aylo-runtime.exe"
        } else {
            "aylo-runtime"
        };
        assert!(engine.path.join("runtime").join(exe).is_file());
        assert!(
            engine
                .path
                .join("templates")
                .join("game")
                .join("project.luau")
                .is_file()
        );
        assert!(
            !dir.path()
                .join("downloads")
                .join(format!("{}.part", release.version))
                .exists()
        );
        let events = events.lock().unwrap();
        assert!(events.iter().any(|e| matches!(e, InstallEvent::Downloading { .. })));
        eprintln!(
            "installed {} ({} bytes), {} events",
            engine.version,
            engine.size_bytes,
            events.len()
        );
    }

    #[test]
    fn sizes_read_well() {
        assert_eq!(human_size(512), "512 bytes");
        assert_eq!(human_size(115_000_000), "115 MB");
        assert_eq!(human_size(2_400_000_000), "2 GB");
    }

    #[test]
    fn refuses_when_the_disk_is_too_small() {
        let dir = tempfile::tempdir().unwrap();
        let error = check_space(dir.path(), u64::MAX, "Installing 0.1.0").unwrap_err();
        assert_eq!(error.kind(), "no_space");
        assert!(error.to_string().starts_with("Installing 0.1.0 needs about"));
        check_space(dir.path(), 1, "Installing 0.1.0").unwrap();
    }
}
