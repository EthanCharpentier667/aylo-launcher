//! Starting the editor and the game, and reporting failures (LCH-10).
//!
//! The command lines are the engine contract's (Running it): the executable of the install, the game folder as its
//! argument and working directory. Processes start detached, so closing the launcher leaves them running, with their
//! output in a log file per run.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::AppError;
use crate::catalog::platform::Os;

/// How many run logs are kept per project.
pub const KEEP_LOGS: usize = 20;
/// An exit sooner than this after the start is a failed start.
pub const START_WINDOW: Duration = Duration::from_secs(5);
/// How many lines of the log a failed start shows.
pub const TAIL_LINES: usize = 40;

/// What to start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RunKind {
    Editor,
    Game,
    /// The game's server.
    Server,
}

impl RunKind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Editor => "editor",
            Self::Game => "game",
            Self::Server => "server",
        }
    }
}

/// The OS the launcher runs on.
#[must_use]
pub fn current_os() -> Os {
    if cfg!(target_os = "windows") {
        Os::Windows
    } else if cfg!(target_os = "macos") {
        Os::Macos
    } else {
        Os::Linux
    }
}

/// The executable of `kind` in the install at `install`, for `os`.
#[must_use]
pub fn executable(install: &Path, kind: RunKind, os: Os) -> PathBuf {
    let (folder, name) = match kind {
        RunKind::Editor => ("editor", "aylo-editor"),
        RunKind::Game | RunKind::Server => ("runtime", "aylo-runtime"),
    };
    let file = if os == Os::Windows {
        format!("{name}.exe")
    } else {
        name.to_owned()
    };
    install.join(folder).join(file)
}

/// The arguments of `kind` for the game at `game`.
#[must_use]
pub fn arguments(game: &Path, kind: RunKind) -> Vec<OsString> {
    let mut args = vec![game.as_os_str().to_owned()];
    if kind == RunKind::Server {
        args.push("--server".into());
    }
    args
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// The log file of a new run: `<logs>/<project>-<kind>-<time>.log`.
#[must_use]
pub fn log_file(logs: &Path, project_id: &str, kind: RunKind, at_ms: u64) -> PathBuf {
    logs.join(format!("{project_id}-{}-{at_ms}.log", kind.as_str()))
}

/// The run logs of a project in `logs`, oldest first.
fn run_logs(logs: &Path, project_id: &str) -> Vec<PathBuf> {
    let prefix = format!("{project_id}-");
    let Ok(entries) = fs::read_dir(logs) else {
        return Vec::new();
    };
    let mut found: Vec<(u64, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let rest = name.strip_prefix(&prefix)?.strip_suffix(".log")?;
            let (kind, time) = rest.rsplit_once('-')?;
            if !matches!(kind, "editor" | "game" | "server") {
                return None;
            }
            Some((time.parse().ok()?, entry.path()))
        })
        .collect();
    found.sort();
    found.into_iter().map(|(_, path)| path).collect()
}

/// Deletes the oldest run logs of a project so that at most `keep` are left.
pub fn rotate_logs(logs: &Path, project_id: &str, keep: usize) {
    let all = run_logs(logs, project_id);
    let extra = all.len().saturating_sub(keep);
    for path in all.into_iter().take(extra) {
        if let Err(e) = fs::remove_file(&path) {
            tracing::warn!("{} could not be removed: {e}", path.display());
        }
    }
}

/// The last `lines` lines of the file at `path`; empty when it cannot be read.
#[must_use]
pub fn tail(path: &Path, lines: usize) -> String {
    let Ok(file) = File::open(path) else {
        return String::new();
    };
    let mut last: VecDeque<String> = VecDeque::with_capacity(lines);
    for line in BufReader::new(file).split(b'\n').map_while(Result::ok) {
        if last.len() == lines {
            last.pop_front();
        }
        last.push_back(String::from_utf8_lossy(&line).trim_end_matches('\r').to_owned());
    }
    Vec::from(last).join("\n")
}

/// A process the launcher started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningProcess {
    pub pid: u32,
    pub project_id: String,
    pub kind: RunKind,
    pub version: String,
    pub log: PathBuf,
}

/// The editors and games the launcher started and that still run. Uninstalling their version is refused. Managed
/// state.
#[derive(Debug, Default)]
pub struct RunningEngines(Mutex<Vec<RunningProcess>>);

impl RunningEngines {
    /// Whether a process of `version` is running.
    #[must_use]
    pub fn is_running(&self, version: &str) -> bool {
        self.0
            .lock()
            .is_ok_and(|running| running.iter().any(|p| p.version == version))
    }

    /// Records a started process.
    pub fn started(&self, process: RunningProcess) {
        if let Ok(mut running) = self.0.lock() {
            running.push(process);
        }
    }

    /// Records that the process `pid` exited.
    pub fn exited(&self, pid: u32) {
        if let Ok(mut running) = self.0.lock() {
            running.retain(|p| p.pid != pid);
        }
    }

    /// The processes still running.
    #[must_use]
    pub fn list(&self) -> Vec<RunningProcess> {
        self.0.lock().map(|running| running.clone()).unwrap_or_default()
    }
}

/// What to start, resolved by the command.
#[derive(Debug, Clone)]
pub struct LaunchPlan {
    pub project_id: String,
    pub game: PathBuf,
    pub install: PathBuf,
    pub version: String,
    pub kind: RunKind,
    pub logs: PathBuf,
}

/// How a run ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunEnded {
    pub pid: u32,
    pub project_id: String,
    pub kind: RunKind,
    /// `None` when the process was stopped by a signal.
    pub code: Option<i32>,
    /// Whether it ended within the first seconds with a failure: the start failed.
    pub failed_start: bool,
    pub log: PathBuf,
    /// The end of the log, for a failed start; empty otherwise.
    pub log_tail: String,
}

/// Starts the plan's executable, detached, with its output in a new log file.
///
/// # Errors
///
/// [`AppError::InvalidPackage`] when the executable is missing or cannot be run, [`AppError::Io`] when the log
/// cannot be created.
pub fn start(plan: &LaunchPlan) -> Result<(Child, RunningProcess), AppError> {
    let exe = executable(&plan.install, plan.kind, current_os());
    if !exe.is_file() {
        return Err(AppError::InvalidPackage(format!(
            "Engine {} has no {}. Reinstall it from Installs.",
            plan.version,
            exe.file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
        )));
    }
    fs::create_dir_all(&plan.logs)?;
    rotate_logs(&plan.logs, &plan.project_id, KEEP_LOGS - 1);
    let log = log_file(&plan.logs, &plan.project_id, plan.kind, now_ms());
    let out = File::create(&log)?;
    let err = out.try_clone()?;

    let mut command = Command::new(&exe);
    command
        .args(arguments(&plan.game, plan.kind))
        .current_dir(&plan.game)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err);
    detach(&mut command);
    let child = command.spawn().map_err(|e| {
        let why = match e.kind() {
            std::io::ErrorKind::PermissionDenied => "the system does not allow running it".to_owned(),
            _ => e.to_string(),
        };
        AppError::InvalidPackage(format!(
            "{} of engine {} could not be started: {why}. Reinstall it from Installs.",
            plan.kind.as_str(),
            plan.version
        ))
    })?;
    let process = RunningProcess {
        pid: child.id(),
        project_id: plan.project_id.clone(),
        kind: plan.kind,
        version: plan.version.clone(),
        log,
    };
    Ok((child, process))
}

/// Waits for `child` to exit, and says how it ended. A failure within [`START_WINDOW`] of `started` is a failed
/// start, reported with the end of its log.
#[must_use]
pub fn wait(mut child: Child, process: &RunningProcess, started: Instant) -> RunEnded {
    let status = child.wait();
    let quick = started.elapsed() < START_WINDOW;
    let (code, success) = match &status {
        Ok(status) => (status.code(), status.success()),
        Err(e) => {
            tracing::warn!(pid = process.pid, "the process could not be waited for: {e}");
            (None, true)
        }
    };
    let failed_start = quick && !success;
    RunEnded {
        pid: process.pid,
        project_id: process.project_id.clone(),
        kind: process.kind,
        code,
        failed_start,
        log: process.log.clone(),
        log_tail: if failed_start {
            tail(&process.log, TAIL_LINES)
        } else {
            String::new()
        },
    }
}

/// Detaches the process from the launcher: its own process group on Unix, so the launcher's signals do not reach it;
/// no console and its own group on Windows.
#[cfg(unix)]
fn detach(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

#[cfg(windows)]
fn detach(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
}

/// Shows `path` in the system's file manager: selected on macOS and Windows, its folder opened on Linux.
///
/// # Errors
///
/// [`AppError::NotFound`] when `path` does not exist, [`AppError::Io`] when no file manager can be started.
pub fn reveal(path: &Path) -> Result<(), AppError> {
    if !path.exists() {
        return Err(AppError::NotFound(format!("{} does not exist.", path.display())));
    }
    let mut command = reveal_command(path, current_os());
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let mut child = command.spawn()?;
    // Reap it in the background: the file manager helper exits at once.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// The command that shows `path` in the file manager of `os`.
#[must_use]
pub fn reveal_command(path: &Path, os: Os) -> Command {
    match os {
        Os::Macos => {
            let mut command = Command::new("open");
            command.arg("-R").arg(path);
            command
        }
        Os::Windows => {
            let mut command = Command::new("explorer");
            let mut select = OsString::from("/select,");
            select.push(path.as_os_str());
            command.arg(select);
            command
        }
        Os::Linux => {
            let folder = if path.is_dir() {
                path
            } else {
                path.parent().unwrap_or(path)
            };
            let mut command = Command::new("xdg-open");
            command.arg(folder);
            command
        }
    }
}
