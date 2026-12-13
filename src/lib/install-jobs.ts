import { useSyncExternalStore } from "react";
import { CommandError, type AppError } from "./ipc";
import { cancelInstall, installEngine, type InstallEvent, type InstalledEngine } from "./install";

/** An install in progress, or one that failed and waits for Retry or Dismiss. */
export type InstallJob =
  | { phase: "starting" }
  | { phase: "downloading"; received: number; total: number; bytesPerSecond: number }
  | { phase: "verifying" }
  | { phase: "extracting"; done: number; total: number }
  | { phase: "checking"; done: number; total: number }
  | { phase: "failed"; error: AppError };

export type InstallJobs = ReadonlyMap<string, InstallJob>;

/**
 * The installs of this window, kept outside React so a screen can be left and found again with its progress. One
 * job per version; a finished or cancelled one is removed, a failed one stays until retried or dismissed.
 */
let jobs: InstallJobs = new Map();
const listeners = new Set<() => void>();

function set(version: string, job: InstallJob | null) {
  const next = new Map(jobs);
  if (job) next.set(version, job);
  else next.delete(version);
  jobs = next;
  for (const listener of listeners) listener();
}

function fromEvent(event: InstallEvent): InstallJob | null | undefined {
  switch (event.event) {
    case "downloading":
      return { phase: "downloading", ...event.data };
    case "verifying":
      return { phase: "verifying" };
    case "extracting":
      return { phase: "extracting", ...event.data };
    case "checking":
      return { phase: "checking", ...event.data };
    case "failed":
      return { phase: "failed", error: event.data.error };
    case "done":
    case "cancelled":
      return null;
  }
}

/**
 * Installs `version`, following its progress in the store. Resolves with the engine, or `null` when cancelled;
 * rejects with the error, which also stays on the job until `dismissInstall`.
 */
export async function startInstall(version: string): Promise<InstalledEngine | null> {
  const current = jobs.get(version);
  if (current && current.phase !== "failed") throw new Error(`${version} is already installing.`);
  set(version, { phase: "starting" });
  try {
    const engine = await installEngine(version, (event) => {
      const job = fromEvent(event);
      if (job !== undefined) set(version, job);
    });
    set(version, null);
    return engine;
  } catch (error: unknown) {
    if (error instanceof CommandError && error.kind === "cancelled") {
      set(version, null);
      return null;
    }
    const appError: AppError =
      error instanceof CommandError
        ? { kind: error.kind, message: error.message }
        : { kind: "internal", message: String(error) };
    set(version, { phase: "failed", error: appError });
    throw error;
  }
}

/** Stops an install in progress; the job goes away once the backend has cleaned up. */
export function stopInstall(version: string): Promise<void> {
  return cancelInstall(version);
}

/** Forgets a failed install. */
export function dismissInstall(version: string) {
  if (jobs.get(version)?.phase === "failed") set(version, null);
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function snapshot() {
  return jobs;
}

/** The installs in progress or failed, by version. */
export function useInstallJobs(): InstallJobs {
  return useSyncExternalStore(subscribe, snapshot);
}
