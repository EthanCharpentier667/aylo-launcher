import { createContext, use } from "react";

/** What the sidebar shows besides navigation. Filled by the installer (LCH-07) and the updater (LCH-16). */
export interface AppStatus {
  /** Downloads and installs in progress. */
  runningInstalls: number;
  /** A launcher update is downloaded and ready. */
  updateReady: boolean;
}

export const AppStatusContext = createContext<AppStatus>({
  runningInstalls: 0,
  updateReady: false,
});

export function useAppStatus(): AppStatus {
  return use(AppStatusContext);
}
