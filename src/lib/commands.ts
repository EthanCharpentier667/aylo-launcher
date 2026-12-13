import { call } from "./ipc";

/** The answer of `ping`; mirrors `Pong` in `src-tauri/src/commands/app.rs`. */
export interface Pong {
  version: string;
}

/** Checks that the backend answers, and returns the launcher's version. */
export function ping(): Promise<Pong> {
  return call<Pong>("ping");
}

/** Asks for a folder with the system's picker. Resolves with `null` when the user cancels. */
export function pickFolder(title: string, start?: string): Promise<string | null> {
  return call<string | null>("pick_folder", { title, start: start ?? null });
}
