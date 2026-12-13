import { useState } from "react";
import { RouterProvider, createMemoryRouter } from "react-router";
import type { Screen } from "@/lib/settings";
import { pathOf } from "./routes";
import { useSettings } from "./settings-context";
import { Shell } from "./Shell";

/** Made once, on the screen the launcher opens on: later settings changes must not reset navigation. */
function Router({ start }: { start: Screen }) {
  const [router] = useState(() =>
    createMemoryRouter([{ path: "*", element: <Shell /> }], { initialEntries: [pathOf(start)] }),
  );
  return <RouterProvider router={router} />;
}

/** Opens on the last screen once the settings are read; with no settings, on Projects. */
export function App() {
  const { state } = useSettings();
  // Settings are local and arrive within milliseconds: keep the window blank rather than flash a screen.
  if (state.status === "loading") return <div className="h-dvh bg-bg" />;
  return <Router start={state.status === "ready" ? state.settings.lastScreen : "projects"} />;
}
