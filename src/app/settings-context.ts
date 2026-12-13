import { createContext, use } from "react";
import type { CommandError } from "@/lib/ipc";
import type { Settings, SettingsPatch } from "@/lib/settings";

export type SettingsState =
  | { status: "loading" }
  | { status: "ready"; settings: Settings }
  | { status: "error"; error: CommandError };

export interface SettingsContextValue {
  state: SettingsState;
  /** Saves a change; rejects with a `CommandError` and changes nothing when it is refused. */
  update: (patch: SettingsPatch) => Promise<Settings>;
  /** Reads the settings again, after an error. */
  reload: () => void;
}

export const SettingsContext = createContext<SettingsContextValue | null>(null);

export function useSettings(): SettingsContextValue {
  const value = use(SettingsContext);
  if (!value) throw new Error("useSettings must be used inside <SettingsProvider>.");
  return value;
}

/** The settings once loaded, or `null`: for components that also live outside the app, like the gallery. */
export function useOptionalSettings(): SettingsContextValue | null {
  return use(SettingsContext);
}
