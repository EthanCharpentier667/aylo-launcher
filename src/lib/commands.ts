import { call } from "./ipc";

/** The answer of `ping`; mirrors `Pong` in `src-tauri/src/commands/app.rs`. */
export interface Pong {
  version: string;
}

/** Checks that the backend answers, and returns the launcher's version. */
export function ping(): Promise<Pong> {
  return call<Pong>("ping");
}
