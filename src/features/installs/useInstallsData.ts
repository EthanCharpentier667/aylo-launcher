import { useCallback, useEffect, useState } from "react";
import { getCatalog, type Catalog } from "@/lib/catalog";
import { CommandError } from "@/lib/ipc";
import { listInstalled, onEnginesChanged, type InstalledEngine } from "@/lib/install";

export type Loaded<T> =
  { status: "loading" } | { status: "ready"; data: T } | { status: "error"; error: CommandError };

function asCommandError(error: unknown): CommandError {
  return error instanceof CommandError
    ? error
    : new CommandError({ kind: "internal", message: String(error) });
}

/**
 * The list of engine versions. Asked again when the enabled channels change (`channelsKey`) and on `refresh`,
 * keeping the current list on screen meanwhile.
 */
export function useCatalog(channelsKey: string) {
  const [state, setState] = useState<Loaded<Catalog>>({ status: "loading" });
  const [refreshing, setRefreshing] = useState(false);

  const load = useCallback((force: boolean, isActive: () => boolean = () => true) => {
    return getCatalog(force).then(
      (catalog) => {
        if (isActive()) setState({ status: "ready", data: catalog });
      },
      (error: unknown) => {
        if (!isActive()) return;
        // A failed refresh keeps the list on screen; only a first load shows the error in its place.
        setState((current) =>
          current.status === "ready" ? current : { status: "error", error: asCommandError(error) },
        );
      },
    );
  }, []);

  useEffect(() => {
    let active = true;
    void load(false, () => active);
    return () => {
      active = false;
    };
  }, [load, channelsKey]);

  const refresh = useCallback(() => {
    setRefreshing(true);
    void load(true).finally(() => {
      setRefreshing(false);
    });
  }, [load]);

  return { state, refreshing, refresh };
}

/** The installed engine versions, read again whenever one is installed or uninstalled. */
export function useInstalled() {
  const [state, setState] = useState<Loaded<InstalledEngine[]>>({ status: "loading" });
  const [generation, setGeneration] = useState(0);

  useEffect(() => {
    let active = true;
    listInstalled().then(
      (engines) => {
        if (active) setState({ status: "ready", data: engines });
      },
      (error: unknown) => {
        if (active) setState({ status: "error", error: asCommandError(error) });
      },
    );
    return () => {
      active = false;
    };
  }, [generation]);

  useEffect(() => {
    const unlisten = onEnginesChanged(() => {
      setGeneration((n) => n + 1);
    });
    return () => {
      void unlisten.then((stop) => {
        stop();
      });
    };
  }, []);

  const reload = useCallback(() => {
    setGeneration((n) => n + 1);
  }, []);

  return { state, reload };
}
