//! Starting the editor and the game, and reporting failures (LCH-10).
//!
//! The command lines are the engine contract's (Running it): the executable of the install, the game folder as its
//! argument and working directory. Processes start detached, so closing the launcher leaves them running, with their
//! output in a log file per run. Until then the launcher can stop a game and its server, never an editor, which may
//! hold unsaved work.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use shared_child::SharedChild;

use crate::AppError;
use crate::catalog::platform::Os;

/// How many run logs are kept per project.
pub const KEEP_LOGS: usize = 20;
/// An exit sooner than this after the start is a failed start.
pub const START_WINDOW: Duration = Duration::from_secs(5);
/// How many lines of the log a failed start shows.
pub const TAIL_LINES: usize = 40;

/// What to start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

/// A started process, which one thread waits for while another may stop it.
#[derive(Debug)]
pub struct Run {
    pub process: RunningProcess,
    child: SharedChild,
    /// A server started by Play: it stops with the project's last game.
    with_game: bool,
    /// Whether the launcher stopped it, so its end is not a failure.
    stopped: AtomicBool,
}

impl Run {
    /// Ends the process at once, as closing a terminal does. Nothing happens when it already ended.
    ///
    /// # Errors
    ///
    /// [`AppError::Io`] when the system refuses.
    pub fn stop(&self) -> Result<(), AppError> {
        self.stopped.store(true, Ordering::Relaxed);
        self.child.kill()?;
        Ok(())
    }
}

/// The editors and games the launcher started and that still run. Uninstalling their version is refused. Managed
/// state.
#[derive(Debug, Default)]
pub struct RunningEngines(Mutex<Vec<Arc<Run>>>);

impl RunningEngines {
    /// Whether a process of `version` is running.
    #[must_use]
    pub fn is_running(&self, version: &str) -> bool {
        self.0
            .lock()
            .is_ok_and(|running| running.iter().any(|r| r.process.version == version))
    }

    /// Records a started process.
    pub fn started(&self, run: Arc<Run>) {
        if let Ok(mut running) = self.0.lock() {
            running.push(run);
        }
    }

    /// Records that the process `pid` exited.
    pub fn exited(&self, pid: u32) {
        if let Ok(mut running) = self.0.lock() {
            running.retain(|r| r.process.pid != pid);
        }
    }

    /// The processes still running.
    #[must_use]
    pub fn list(&self) -> Vec<RunningProcess> {
        self.0
            .lock()
            .map(|running| running.iter().map(|r| r.process.clone()).collect())
            .unwrap_or_default()
    }

    /// Whether a process of `kind` runs for the project.
    #[must_use]
    pub fn has(&self, project_id: &str, kind: RunKind) -> bool {
        !self.of(project_id, kind).is_empty()
    }

    /// The project's processes of `kind`.
    #[must_use]
    pub fn of(&self, project_id: &str, kind: RunKind) -> Vec<Arc<Run>> {
        self.0
            .lock()
            .map(|running| {
                running
                    .iter()
                    .filter(|r| r.process.project_id == project_id && r.process.kind == kind)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The servers Play started for the project, once none of its games runs any more: nobody is left to play on them.
    #[must_use]
    pub fn left_alone(&self, project_id: &str) -> Vec<Arc<Run>> {
        if self.has(project_id, RunKind::Game) {
            return Vec::new();
        }
        let mut servers = self.of(project_id, RunKind::Server);
        servers.retain(|r| r.with_game);
        servers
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
    /// For a server: stop it with the project's last game.
    pub with_game: bool,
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
pub fn start(plan: &LaunchPlan) -> Result<Run, AppError> {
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
    let child = SharedChild::spawn(&mut command).map_err(|e| {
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
    Ok(Run {
        process,
        child,
        with_game: plan.with_game,
        stopped: AtomicBool::new(false),
    })
}

/// Waits for `run` to exit, and says how it ended. A failure within [`START_WINDOW`] of `started` is a failed start,
/// reported with the end of its log, unless the launcher stopped it.
#[must_use]
pub fn wait(run: &Run, started: Instant) -> RunEnded {
    let process = &run.process;
    let status = run.child.wait();
    let quick = started.elapsed() < START_WINDOW;
    let (code, success) = match &status {
        Ok(status) => (status.code(), status.success()),
        Err(e) => {
            tracing::warn!(pid = process.pid, "the process could not be waited for: {e}");
            (None, true)
        }
    };
    let failed_start = quick && !success && !run.stopped.load(Ordering::Relaxed);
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

/// Opens `path` with the system's default app: a page in the browser, a folder in the file manager.
///
/// # Errors
///
/// [`AppError::NotFound`] when `path` does not exist, [`AppError::Io`] when no app can be started.
pub fn open_path(path: &Path) -> Result<(), AppError> {
    if !path.exists() {
        return Err(AppError::NotFound(format!("{} does not exist.", path.display())));
    }
    let mut command = open_command(path, current_os());
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let mut child = command.spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Opens a web page in the default browser. Only `https` links are opened.
///
/// # Errors
///
/// [`AppError::InvalidInput`] for another kind of link, [`AppError::Io`] when the browser cannot be started.
pub fn open_url(url: &str) -> Result<(), AppError> {
    if !url.starts_with("https://") || url.chars().any(char::is_whitespace) {
        return Err(AppError::InvalidInput(format!(
            "{url} is not a web page the launcher opens."
        )));
    }
    let mut command = open_command(Path::new(url), current_os());
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let mut child = command.spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// The command that opens `path` with the default app of `os`.
#[must_use]
pub fn open_command(path: &Path, os: Os) -> Command {
    let program = match os {
        Os::Macos => "open",
        Os::Windows => "explorer",
        Os::Linux => "xdg-open",
    };
    let mut command = Command::new(program);
    command.arg(path);
    command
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_only_web_pages() {
        for url in [
            "http://example.com",
            "file:///etc/passwd",
            "/Applications/Calculator.app",
            "https://a b",
        ] {
            assert_eq!(open_url(url).unwrap_err().kind(), "invalid_input", "{url}");
        }
    }

    #[test]
    fn builds_the_command_line_of_each_os() {
        let install = Path::new("engines").join("0.1.0");
        let game = Path::new("games").join("My Game");

        assert_eq!(
            executable(&install, RunKind::Editor, Os::Linux),
            install.join("editor").join("aylo-editor")
        );
        assert_eq!(
            executable(&install, RunKind::Game, Os::Macos),
            install.join("runtime").join("aylo-runtime")
        );
        assert_eq!(
            executable(&install, RunKind::Server, Os::Windows),
            install.join("runtime").join("aylo-runtime.exe")
        );
        assert_eq!(
            executable(&install, RunKind::Editor, Os::Windows),
            install.join("editor").join("aylo-editor.exe")
        );
        assert_eq!(arguments(&game, RunKind::Editor), [game.as_os_str()]);
        assert_eq!(arguments(&game, RunKind::Game), [game.as_os_str()]);
        assert_eq!(
            arguments(&game, RunKind::Server),
            [game.as_os_str().to_owned(), OsString::from("--server")]
        );
    }

    #[test]
    fn builds_the_reveal_command_of_each_os() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("project.luau");
        fs::write(&file, "").unwrap();
        let args = |c: &Command| c.get_args().map(ToOwned::to_owned).collect::<Vec<OsString>>();

        let mac = reveal_command(&file, Os::Macos);
        assert_eq!(mac.get_program(), "open");
        assert_eq!(args(&mac), [OsString::from("-R"), file.clone().into_os_string()]);
        let mut select = OsString::from("/select,");
        select.push(file.as_os_str());
        assert_eq!(args(&reveal_command(&file, Os::Windows)), [select]);
        assert_eq!(args(&reveal_command(&file, Os::Linux)), [dir.path().as_os_str()]);
        assert_eq!(args(&reveal_command(dir.path(), Os::Linux)), [dir.path().as_os_str()]);
        assert_eq!(reveal(&dir.path().join("gone")).unwrap_err().kind(), "not_found");
        for (os, program) in [(Os::Macos, "open"), (Os::Windows, "explorer"), (Os::Linux, "xdg-open")] {
            let open = open_command(&file, os);
            assert_eq!(open.get_program(), program);
            assert_eq!(args(&open), [file.clone().into_os_string()]);
        }
        assert_eq!(open_path(&dir.path().join("gone")).unwrap_err().kind(), "not_found");
    }

    #[test]
    fn keeps_the_last_logs_of_each_project() {
        let dir = tempfile::tempdir().unwrap();
        let logs = dir.path();
        for at in 1..=25u64 {
            let kind = if at % 2 == 0 { RunKind::Editor } else { RunKind::Game };
            fs::write(log_file(logs, "abc", kind, at * 1000), "").unwrap();
        }
        fs::write(log_file(logs, "other", RunKind::Editor, 1), "").unwrap();
        fs::write(logs.join("launcher.2026-12-13.log"), "").unwrap();
        fs::write(logs.join("abc-notes.log"), "").unwrap();

        rotate_logs(logs, "abc", KEEP_LOGS);

        let kept = run_logs(logs, "abc");
        assert_eq!(kept.len(), KEEP_LOGS);
        assert_eq!(kept[0], log_file(logs, "abc", RunKind::Editor, 6000));
        assert_eq!(kept[19], log_file(logs, "abc", RunKind::Game, 25000));
        assert!(log_file(logs, "other", RunKind::Editor, 1).exists());
        assert!(logs.join("launcher.2026-12-13.log").exists());
        assert!(logs.join("abc-notes.log").exists());
    }

    #[test]
    fn tails_a_log() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("run.log");
        let text = (1..=50).map(|n| format!("line {n}")).collect::<Vec<_>>().join("\r\n");
        fs::write(&log, text).unwrap();

        let tail = tail(&log, TAIL_LINES);

        assert_eq!(tail.lines().count(), TAIL_LINES);
        assert!(tail.starts_with("line 11\n"));
        assert!(tail.ends_with("line 50"));
        assert_eq!(super::tail(&dir.path().join("gone"), 3), "");
    }

    #[test]
    fn a_missing_executable_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let plan = LaunchPlan {
            project_id: "p".into(),
            game: dir.path().to_path_buf(),
            install: dir.path().join("engine"),
            version: "0.1.0".into(),
            kind: RunKind::Editor,
            with_game: false,
            logs: dir.path().join("logs"),
        };
        let error = start(&plan).unwrap_err();
        assert_eq!(error.kind(), "invalid_package");
        assert!(error.to_string().contains("aylo-editor"));
    }

    #[cfg(unix)]
    mod processes {
        use super::*;
        use std::os::unix::fs::PermissionsExt;

        /// An install whose runtime is a shell script, and a game folder.
        fn setup(script: &str) -> (tempfile::TempDir, LaunchPlan) {
            let dir = tempfile::tempdir().unwrap();
            let install = dir.path().join("engine");
            let exe = executable(&install, RunKind::Game, current_os());
            fs::create_dir_all(exe.parent().unwrap()).unwrap();
            fs::write(&exe, format!("#!/bin/sh\n{script}\n")).unwrap();
            fs::set_permissions(&exe, fs::Permissions::from_mode(0o755)).unwrap();
            let game = dir.path().join("My Game");
            fs::create_dir(&game).unwrap();
            let plan = LaunchPlan {
                project_id: "p1".into(),
                game,
                install,
                version: "0.1.0".into(),
                kind: RunKind::Game,
                with_game: false,
                logs: dir.path().join("logs"),
            };
            (dir, plan)
        }

        #[test]
        fn runs_in_the_game_folder_with_its_output_in_the_log() {
            let (_dir, plan) = setup("echo \"cwd=$(pwd)\"; echo \"args=$*\"; echo oops >&2");

            let run = start(&plan).unwrap();
            let ended = wait(&run, Instant::now());

            assert_eq!(ended.code, Some(0));
            assert!(!ended.failed_start);
            assert_eq!(ended.log_tail, "");
            let log = fs::read_to_string(&run.process.log).unwrap();
            let cwd = fs::canonicalize(&plan.game).unwrap();
            assert!(log.contains(&format!("cwd={}", cwd.display())), "{log}");
            assert!(log.contains(&format!("args={}", plan.game.display())), "{log}");
            assert!(log.contains("oops"), "{log}");
        }

        #[test]
        fn a_quick_failure_is_a_failed_start_with_the_log_tail() {
            let (_dir, plan) = setup("echo 'no window'; echo 'cannot open display'; exit 3");

            let run = start(&plan).unwrap();
            let ended = wait(&run, Instant::now());

            assert_eq!(ended.code, Some(3));
            assert!(ended.failed_start);
            assert_eq!(ended.log_tail, "no window\ncannot open display");
        }

        #[test]
        fn a_failure_after_the_first_seconds_is_not_a_failed_start() {
            let (_dir, plan) = setup("exit 1");

            let run = start(&plan).unwrap();
            let ended = wait(&run, Instant::now().checked_sub(START_WINDOW).unwrap());

            assert_eq!(ended.code, Some(1));
            assert!(!ended.failed_start);
        }

        #[test]
        fn a_server_gets_the_flag() {
            let (_dir, mut plan) = setup("echo \"args=$*\"");
            plan.kind = RunKind::Server;

            let run = start(&plan).unwrap();
            let _ = wait(&run, Instant::now());

            let log = fs::read_to_string(&run.process.log).unwrap();
            assert!(log.contains("--server"), "{log}");
            assert!(
                run.process
                    .log
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("p1-server-")
            );
        }

        #[test]
        fn counts_running_processes_per_version() {
            let (_dir, plan) = setup("exit 0");
            let running = RunningEngines::default();
            assert!(!running.is_running("0.1.0"));

            let first = Arc::new(start(&plan).unwrap());
            let second = Arc::new(start(&plan).unwrap());
            running.started(first.clone());
            running.started(second.clone());
            running.exited(first.process.pid);
            assert!(running.is_running("0.1.0"));
            running.exited(second.process.pid);
            running.exited(second.process.pid);

            assert!(!running.is_running("0.1.0"));
            assert_eq!(running.list(), []);
            let _ = (wait(&first, Instant::now()), wait(&second, Instant::now()));
        }

        #[test]
        fn a_stopped_run_ends_at_once_and_is_not_a_failed_start() {
            let (_dir, plan) = setup("exec sleep 60");
            let run = Arc::new(start(&plan).unwrap());
            let started = Instant::now();
            let waiting = {
                let run = run.clone();
                std::thread::spawn(move || wait(&run, started))
            };

            run.stop().unwrap();
            let ended = waiting.join().unwrap();

            assert!(started.elapsed() < Duration::from_secs(30));
            assert_eq!(ended.code, None);
            assert!(!ended.failed_start);
            run.stop().unwrap(); // Already ended: nothing to do.
        }

        #[test]
        fn only_the_server_of_play_is_left_alone_and_only_after_the_last_game() {
            let (_dir, game) = setup("exit 0");
            let server = LaunchPlan {
                kind: RunKind::Server,
                ..game.clone()
            };
            let play_server = LaunchPlan {
                with_game: true,
                ..server.clone()
            };
            let running = RunningEngines::default();
            let [own, played, first, second] =
                [&server, &play_server, &game, &game].map(|plan| Arc::new(start(plan).unwrap()));
            for run in [&own, &played, &first, &second] {
                running.started(run.clone());
            }
            let left = || {
                running
                    .left_alone("p1")
                    .iter()
                    .map(|r| r.process.pid)
                    .collect::<Vec<_>>()
            };

            assert!(running.has("p1", RunKind::Server));
            assert!(!running.has("p1", RunKind::Editor));
            assert!(!running.has("other", RunKind::Server));
            running.exited(first.process.pid);
            assert!(left().is_empty(), "a second player still plays");
            running.exited(second.process.pid);
            assert_eq!(left(), [played.process.pid]);
            for run in [&own, &played, &first, &second] {
                let _ = wait(run, Instant::now());
            }
        }

        #[test]
        fn an_executable_that_cannot_run_is_reported() {
            let (_dir, plan) = setup("exit 0");
            let exe = executable(&plan.install, RunKind::Game, current_os());
            fs::set_permissions(&exe, fs::Permissions::from_mode(0o644)).unwrap();

            assert_eq!(start(&plan).unwrap_err().kind(), "invalid_package");
        }
    }
}
