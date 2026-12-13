import { useEffect, useMemo, useState, type ReactNode } from "react";
import { onInstallsChanged, runningInstalls } from "@/lib/install";
import { AppStatusContext } from "./status-context";

/** Follows the installs in progress for the sidebar badge. The update dot comes with the updater (LCH-16). */
export function AppStatusProvider({ children }: { children: ReactNode }) {
  const [installing, setInstalling] = useState<string[]>([]);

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
    const unlisten = onInstallsChanged((versions) => {
      if (active) setInstalling(versions);
    });
    return () => {
      active = false;
      void unlisten.then((stop) => {
        stop();
      });
    };
  }, []);

  const value = useMemo(
    () => ({ runningInstalls: installing.length, updateReady: false }),
    [installing.length],
  );
  return <AppStatusContext value={value}>{children}</AppStatusContext>;
}
