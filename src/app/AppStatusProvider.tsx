import { useEffect, useMemo, useState, type ReactNode } from "react";
import { onInstallsChanged, runningInstalls } from "@/lib/install";
import { getUpdateStatus, onUpdateStatus, type UpdateStatus } from "@/lib/updater";
import { AppStatusContext } from "./status-context";

/** Follows the installs in progress for the sidebar badge, and the launcher's update for its dot. */
export function AppStatusProvider({ children }: { children: ReactNode }) {
  const [installing, setInstalling] = useState<string[]>([]);
  const [update, setUpdate] = useState<UpdateStatus>({ state: "idle" });

  useEffect(() => {
    let active = true;
    runningInstalls().then(
      (versions) => {
        if (active) setInstalling(versions);
      },
      (error: unknown) => {
        console.error("The installs in progress could not be read.", error);
      },
    );
    getUpdateStatus().then(
      (status) => {
        if (active) setUpdate(status);
      },
      (error: unknown) => {
        console.error("The update status could not be read.", error);
      },
    );
    const unlistenInstalls = onInstallsChanged((versions) => {
      if (active) setInstalling(versions);
    });
    const unlistenUpdate = onUpdateStatus((status) => {
      if (active) setUpdate(status);
    });
    return () => {
      active = false;
      for (const unlisten of [unlistenInstalls, unlistenUpdate]) {
        void unlisten.then((stop) => {
          stop();
        });
      }
    };
  }, []);

  const value = useMemo(
    () => ({
      runningInstalls: installing.length,
      updateReady: update.state === "ready",
      update,
    }),
    [installing.length, update],
  );
  return <AppStatusContext value={value}>{children}</AppStatusContext>;
}
