import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { call } from "./ipc";

/** Mirrors `src-tauri/src/launch`. */
export type RunKind = "editor" | "game" | "server";

/** An editor or a game the launcher started, still running. */
export interface RunningProcess {
  pid: number;
  projectId: string;
  kind: RunKind;
  version: string;
  /** Its log file. */
  log: string;
}

/** How a run ended. `failedStart`: it failed within the first seconds; `logTail` then holds the end of its log. */
export interface RunEnded {
  pid: number;
  projectId: string;
  kind: RunKind;
  /** `null` when the process was stopped by a signal. */
  code: number | null;
  failedStart: boolean;
  log: string;
  logTail: string;
}

export const RUNNING_CHANGED = "running-changed";
export const RUN_ENDED = "run-ended";

/**
 * Opens a project in the editor of its engine version. Rejects with `not_found` when the project, its folder or its
 * engine is missing, and `invalid_package` when the editor cannot start.
 */
export function openInEditor(projectId: string): Promise<RunningProcess> {
  return call<RunningProcess>("open_in_editor", { projectId });
}

/** Runs a project's game, or its server. */
export function runGame(projectId: string, server = false): Promise<RunningProcess> {
  return call<RunningProcess>("run_game", { projectId, server });
}

/**
 * Plays a project's game: starts its server, unless one already runs, and a game that joins it. That server stops when
 * the project's last game closes.
 */
export function playGame(projectId: string): Promise<RunningProcess> {
  return call<RunningProcess>("play_game", { projectId });
}

/** Stops a project's games, its server, or both without `kind`. The editor is never stopped: it may hold unsaved work. */
export function stopGame(projectId: string, kind?: "game" | "server"): Promise<void> {
  return call<undefined>("stop_game", { projectId, kind: kind ?? null });
}

export function runningProcesses(): Promise<RunningProcess[]> {
  return call<RunningProcess[]>("running_processes");
}

/** Shows a file or a folder in the system's file manager. */
export function revealInFolder(path: string): Promise<void> {
  return call<undefined>("reveal_in_folder", { path });
}

/** Opens the offline manual of an installed version in the browser. Rejects with `not_found` when it has none. */
export function openManual(version: string): Promise<void> {
  return call<undefined>("open_manual", { version });
}

/** Calls `handler` with the running processes whenever one starts or exits. */
export function onRunningChanged(
  handler: (running: RunningProcess[]) => void,
): Promise<UnlistenFn> {
  return listen<RunningProcess[]>(RUNNING_CHANGED, (event) => {
    handler(event.payload);
  });
}

/** Calls `handler` when a started process exits; a failed start carries the end of its log. */
export function onRunEnded(handler: (ended: RunEnded) => void): Promise<UnlistenFn> {
  return listen<RunEnded>(RUN_ENDED, (event) => {
    handler(event.payload);
  });
}
