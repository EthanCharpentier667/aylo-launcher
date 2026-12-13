import { createContext, use } from "react";
import type { UpdateStatus } from "@/lib/updater";

/** What the sidebar shows besides navigation: the installs running and the launcher's update. */
export interface AppStatus {
  /** Downloads and installs in progress. */
  runningInstalls: number;
  /** A launcher update is downloaded and ready. */
  updateReady: boolean;
  /** Where the launcher's update stands. */
  update: UpdateStatus;
}

export const AppStatusContext = createContext<AppStatus>({
  runningInstalls: 0,
  updateReady: false,
  update: { state: "idle" },
});

export function useAppStatus(): AppStatus {
  return use(AppStatusContext);
}
