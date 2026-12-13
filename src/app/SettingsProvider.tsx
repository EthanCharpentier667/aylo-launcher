import { useCallback, useEffect, useMemo, useState, type ReactNode } from "react";
import { CommandError } from "@/lib/ipc";
import { getSettings, onSettingsChanged, updateSettings, type SettingsPatch } from "@/lib/settings";
import { SettingsContext, type SettingsState } from "./settings-context";

function asCommandError(error: unknown): CommandError {
  return error instanceof CommandError
    ? error
    : new CommandError({ kind: "internal", message: String(error) });
}

/** Loads the settings from the Rust side and keeps them in step with every change, from any window. */
export function SettingsProvider({ children }: { children: ReactNode }) {
  const [state, setState] = useState<SettingsState>({ status: "loading" });
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let active = true;
    getSettings().then(
      (settings) => {
        if (active) setState({ status: "ready", settings });
      },
      (error: unknown) => {
        if (active) setState({ status: "error", error: asCommandError(error) });
      },
    );
    const unlisten = onSettingsChanged((settings) => {
      if (active) setState({ status: "ready", settings });
    });
    return () => {
      active = false;
      void unlisten.then((stop) => {
        stop();
      });
    };
  }, [attempt]);

  const update = useCallback(async (patch: SettingsPatch) => {
    const settings = await updateSettings(patch);
    setState({ status: "ready", settings });
    return settings;
  }, []);

  const reload = useCallback(() => {
    setState({ status: "loading" });
    setAttempt((n) => n + 1);
  }, []);

  const value = useMemo(() => ({ state, update, reload }), [state, update, reload]);
  return <SettingsContext value={value}>{children}</SettingsContext>;
}
