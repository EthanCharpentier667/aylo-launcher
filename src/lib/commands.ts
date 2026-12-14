import { call } from "./ipc";

/** The answer of `ping`; mirrors `Pong` in `src-tauri/src/commands/app.rs`. */
export interface Pong {
  version: string;
}

/** Checks that the backend answers, and returns the launcher's version. */
export function ping(): Promise<Pong> {
  return call<Pong>("ping");
}

/** Tells the backend the first screen shows, so it logs how long the start took. */
export function appReady(): Promise<void> {
  return call<undefined>("app_ready");
}

/** Asks for a folder with the system's picker. Resolves with `null` when the user cancels. */
export function pickFolder(title: string, start?: string): Promise<string | null> {
  return call<string | null>("pick_folder", { title, start: start ?? null });
}

/** Opens an `https` page in the default browser. */
export function openUrl(url: string): Promise<void> {
  return call<undefined>("open_url", { url });
}

/** Opens the launcher's logs folder in the file manager. */
export function openLogs(): Promise<void> {
  return call<undefined>("open_logs");
}

/** A third-party package the app ships, as `scripts/licenses.mjs` lists it at build time. */
export interface License {
  name: string;
  version: string;
  license: string;
  source: "npm" | "crate";
}

/** The licenses of the app's third-party packages. Rejects in a dev build that has not listed them yet. */
export async function getLicenses(): Promise<License[]> {
  const response = await fetch("/licenses.json");
  if (!response.ok) throw new Error("The list of licenses is made when the app is built.");
  return (await response.json()) as License[];
}
