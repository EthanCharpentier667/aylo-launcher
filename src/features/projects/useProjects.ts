import { useCallback, useEffect, useState } from "react";
import { CommandError } from "@/lib/ipc";
import { onEnginesChanged } from "@/lib/install";
import {
  onRunningChanged,
  runningProcesses,
  type RunKind,
  type RunningProcess,
} from "@/lib/launch";
import { listProjects, onProjectsChanged, type ProjectEntry } from "@/lib/projects";

export type ProjectsState =
  | { status: "loading" }
  | { status: "ready"; projects: ProjectEntry[] }
  | { status: "error"; error: CommandError };

function subscribe(listen: (handler: () => void) => Promise<() => void>, handler: () => void) {
  const unlisten = listen(handler);
  return () => {
    void unlisten.then((stop) => {
      stop();
    });
  };
}

/** The projects with their status, read again when the list or the installed engines change. */
export function useProjects() {
  const [state, setState] = useState<ProjectsState>({ status: "loading" });
  const [generation, setGeneration] = useState(0);

  useEffect(() => {
    let active = true;
    listProjects().then(
      (projects) => {
        if (active) setState({ status: "ready", projects });
      },
      (error: unknown) => {
        if (!active) return;
        setState({
          status: "error",
          error:
            error instanceof CommandError
              ? error
              : new CommandError({ kind: "internal", message: String(error) }),
        });
      },
    );
    return () => {
      active = false;
    };
  }, [generation]);

  const reload = useCallback(() => {
    setGeneration((n) => n + 1);
  }, []);

  useEffect(() => {
    const stopProjects = subscribe(onProjectsChanged, reload);
    const stopEngines = subscribe(onEnginesChanged, reload);
    return () => {
      stopProjects();
      stopEngines();
    };
  }, [reload]);

  return { state, reload };
}

/** What runs for each project, by its id: a project with nothing running is absent. */
export function useRunningProjects(): ReadonlyMap<string, ReadonlySet<RunKind>> {
  const [running, setRunning] = useState<ReadonlyMap<string, ReadonlySet<RunKind>>>(new Map());
  useEffect(() => {
    let active = true;
    const update = (list: RunningProcess[]) => {
      if (!active) return;
      const kinds = new Map<string, Set<RunKind>>();
      for (const { projectId, kind } of list) {
        const known = kinds.get(projectId);
        if (known) known.add(kind);
        else kinds.set(projectId, new Set([kind]));
      }
      setRunning(kinds);
    };
    runningProcesses().then(update, () => undefined);
    const unlisten = onRunningChanged(update);
    return () => {
      active = false;
      void unlisten.then((stop) => {
        stop();
      });
    };
  }, []);
  return running;
}
