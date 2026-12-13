import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { call } from "./ipc";

/** Mirrors `src-tauri/src/settings/mod.rs`. */
export type ThemeSetting = "dark" | "light" | "system";
export type Screen = "projects" | "installs" | "learn" | "settings";

export interface Channels {
  preview: boolean;
  nightly: boolean;
}

export interface Settings {
  version: number;
  theme: ThemeSetting;
  /** `null`: `<Documents>/AYLO Projects`. */
  projectsDir: string | null;
  /** `null`: `<app data>/engines`. */
  enginesDir: string | null;
  channels: Channels;
  lastScreen: Screen;
  firstRunDone: boolean;
  /** The engine version new projects use. */
  defaultEngine: string | null;
  projectsView: ProjectsView;
  projectsSort: ProjectsSort;
}

export type ProjectsView = "grid" | "list";
/** `recent`: the most recently opened first. */
export type ProjectsSort = "recent" | "name";

/** Only the fields given change; a folder set to `null` goes back to its default. */
export type SettingsPatch = Partial<Omit<Settings, "version" | "defaultEngine">>;

/** The folders in use once the settings are applied. */
export interface AppPaths {
  enginesDir: string;
  projectsDir: string;
  cacheDir: string;
  logsDir: string;
  configDir: string;
}

export const SETTINGS_CHANGED = "settings-changed";

export function getSettings(): Promise<Settings> {
  return call<Settings>("get_settings");
}

/** Rejects with `invalid_input` when a folder cannot be used; nothing changes then. */
export function updateSettings(patch: SettingsPatch): Promise<Settings> {
  return call<Settings>("update_settings", { patch });
}

export function getAppPaths(): Promise<AppPaths> {
  return call<AppPaths>("get_app_paths");
}

/** Calls `handler` with the new settings after every change, from any window. */
export function onSettingsChanged(handler: (settings: Settings) => void): Promise<UnlistenFn> {
  return listen<Settings>(SETTINGS_CHANGED, (event) => {
    handler(event.payload);
  });
}
