import { useEffect, useState } from "react";
import { appReady } from "@/lib/commands";
import { RouterProvider, createMemoryRouter } from "react-router";
import { WELCOME_PATH, pathOf } from "./routes";
import { useSettings } from "./settings-context";
import { Shell } from "./Shell";

/** Made once, on the screen the launcher opens on: later settings changes must not reset navigation. */
function Router({ start }: { start: string }) {
  const [router] = useState(() =>
    createMemoryRouter([{ path: "*", element: <Shell /> }], { initialEntries: [start] }),
  );
  return <RouterProvider router={router} />;
}

/** Opens on the welcome the first time, then on the last screen; with no settings, on Projects. */
export function App() {
  const { state } = useSettings();
  const loading = state.status === "loading";
  // Effects run once the first screen is painted: the backend logs the cold start from there.
  useEffect(() => {
    if (!loading) appReady().catch(() => undefined);
  }, [loading]);
  // Settings are local and arrive within milliseconds: keep the window blank rather than flash a screen.
  if (loading) return <div className="h-dvh bg-bg" />;
  if (state.status === "error") return <Router start={pathOf("projects")} />;
  const { firstRunDone, lastScreen } = state.settings;
  return <Router start={firstRunDone ? pathOf(lastScreen) : WELCOME_PATH} />;
}
