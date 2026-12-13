import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { call } from "./ipc";

/** Mirrors `UpdateStatus` in `src-tauri/src/updater/mod.rs`. Times are milliseconds since the epoch. */
export type UpdateStatus =
  | { state: "idle" }
  | { state: "checking" }
  | { state: "upToDate"; checkedAt: number }
  | { state: "downloading"; version: string; received: number; total: number | null }
  | { state: "ready"; version: string; notes: string | null; date: number | null }
  | { state: "failed"; error: { kind: string; message: string }; checkedAt: number };

export const UPDATE_STATUS = "update-status";

/** The status; `idle` from a backend that answers nothing, like the mocks of the tests. */
export async function getUpdateStatus(): Promise<UpdateStatus> {
  return (await call<UpdateStatus | null>("update_status")) ?? { state: "idle" };
}

/** Looks for an update now and downloads it; a failure comes back as a `failed` status. */
export function checkForUpdate(): Promise<UpdateStatus> {
  return call<UpdateStatus>("check_for_update");
}

/** Installs the downloaded update and restarts the launcher; it only resolves if the install fails to restart. */
export function installUpdate(): Promise<void> {
  return call<undefined>("install_update");
}

export function onUpdateStatus(handler: (status: UpdateStatus) => void): Promise<UnlistenFn> {
  return listen<UpdateStatus>(UPDATE_STATUS, (event) => {
    handler(event.payload);
  });
}
