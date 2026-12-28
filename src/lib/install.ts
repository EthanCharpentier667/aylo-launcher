import { Channel } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AppError } from "./ipc";
import { call } from "./ipc";
import type { Settings } from "./settings";

/** Mirrors `src-tauri/src/install`. */
export interface InstalledEngine {
  version: string;
  path: string;
  sizeBytes: number;
  platform: string;
  arch: string;
  commit: string | null;
  hasManual: boolean;
}

/** What an install reports, in order. */
export type InstallEvent =
  | { event: "downloading"; data: { received: number; total: number; bytesPerSecond: number } }
  | { event: "verifying" }
  | { event: "extracting"; data: { done: number; total: number } }
  | { event: "checking"; data: { done: number; total: number } }
  | { event: "done"; data: { engine: InstalledEngine } }
  | { event: "failed"; data: { error: AppError } }
  | { event: "cancelled" };

export const INSTALLS_CHANGED = "installs-changed";
export const ENGINES_CHANGED = "engines-changed";

/**
 * Installs `version`, calling `onEvent` with its progress. Resolves with the engine; rejects with the error (also
 * sent as a `failed` event), `cancelled` included. The first engine installed becomes the default.
 */
export function installEngine(
  version: string,
  onEvent: (event: InstallEvent) => void,
): Promise<InstalledEngine> {
  const channel = new Channel<InstallEvent>();
  channel.onmessage = onEvent;
  return call<InstalledEngine>("install_engine", { version, onEvent: channel });
}

/** Stops an install; it removes its partial files. */
export function cancelInstall(version: string): Promise<void> {
  return call<undefined>("cancel_install", { version });
}

export function runningInstalls(): Promise<string[]> {
  return call<string[]>("running_installs");
}

export function listInstalled(): Promise<InstalledEngine[]> {
  return call<InstalledEngine[]>("list_installed");
}

/** Whether the engine `version` is older than `than`, compared as SemVer by the Rust side. */
export function isOlderEngine(version: string, than: string): Promise<boolean> {
  return call<boolean>("is_older_engine", { version, than });
}

/** Refused with `conflict` while the version is being installed or its editor or game runs. */
export function uninstallEngine(version: string): Promise<void> {
  return call<undefined>("uninstall_engine", { version });
}

/** `null` clears the default. */
export function setDefaultEngine(version: string | null): Promise<Settings> {
  return call<Settings>("set_default_engine", { version });
}

/** Calls `handler` with the versions being installed whenever an install starts or ends. */
export function onInstallsChanged(handler: (versions: string[]) => void): Promise<UnlistenFn> {
  return listen<string[]>(INSTALLS_CHANGED, (event) => {
    handler(event.payload);
  });
}

/** Calls `handler` after an engine is installed or uninstalled. */
export function onEnginesChanged(handler: () => void): Promise<UnlistenFn> {
  return listen(ENGINES_CHANGED, () => {
    handler();
  });
}
