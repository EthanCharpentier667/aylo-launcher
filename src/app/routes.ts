import type { Screen } from "@/lib/settings";

/** The screens of the sidebar, in order, with their shortcuts (docs/design.md). */
export const screens = [
  { screen: "projects", path: "/projects", keys: "mod+1" },
  { screen: "installs", path: "/installs", keys: "mod+2" },
  { screen: "learn", path: "/learn", keys: "mod+3" },
  { screen: "settings", path: "/settings", keys: "mod+," },
] as const satisfies readonly { screen: Screen; path: string; keys: string }[];

/** The first run's welcome, which fills the window without the sidebar. */
export const WELCOME_PATH = "/welcome";

export function pathOf(screen: Screen): string {
  return `/${screen}`;
}

export function screenOf(pathname: string): Screen | null {
  return (
    screens.find((s) => pathname === s.path || pathname.startsWith(`${s.path}/`))?.screen ?? null
  );
}
