import { useCallback, useEffect, useMemo, useState, type ReactNode } from "react";
import { useOptionalSettings } from "./settings-context";
import { THEME_STORAGE_KEY, ThemeContext, type Theme, type ThemeChoice } from "./theme-context";

const lightQuery = "(prefers-color-scheme: light)";

function readChoice(): ThemeChoice {
  try {
    const stored = localStorage.getItem(THEME_STORAGE_KEY);
    if (stored === "dark" || stored === "light" || stored === "system") return stored;
  } catch {
    // Storage unavailable: keep the default.
  }
  return "dark";
}

function cache(choice: ThemeChoice) {
  try {
    localStorage.setItem(THEME_STORAGE_KEY, choice);
  } catch {
    // Storage unavailable: the next start may flash the default theme once.
  }
}

function systemTheme(): Theme {
  return window.matchMedia(lightQuery).matches ? "light" : "dark";
}

/** Applies the theme on <html data-theme>, follows the OS when the choice is `system`, and remembers the choice. */
export function ThemeProvider({ children }: { children: ReactNode }) {
  const [localChoice, setLocalChoice] = useState<ThemeChoice>(readChoice);
  const [system, setSystem] = useState<Theme>(systemTheme);

  useEffect(() => {
    const query = window.matchMedia(lightQuery);
    const onChange = () => {
      setSystem(query.matches ? "light" : "dark");
    };
    query.addEventListener("change", onChange);
    return () => {
      query.removeEventListener("change", onChange);
    };
  }, []);

  // The settings are the source of truth; localStorage is only a cache for the first paint (theme-init.js).
  const settingsContext = useOptionalSettings();
  const saved =
    settingsContext?.state.status === "ready" ? settingsContext.state.settings.theme : null;
  const update = settingsContext?.update;

  const choice = saved ?? localChoice;

  const theme: Theme = choice === "system" ? system : choice;

  useEffect(() => {
    const root = document.documentElement;
    if (root.dataset.theme === theme) return;
    // Switch at once: without this, every control would fade between the two themes for 150 ms.
    root.classList.add("theme-switching");
    root.dataset.theme = theme;
    const frame = requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        root.classList.remove("theme-switching");
      });
    });
    return () => {
      cancelAnimationFrame(frame);
      root.classList.remove("theme-switching");
    };
  }, [theme]);

  useEffect(() => {
    if (saved) cache(saved);
  }, [saved]);

  const setChoice = useCallback(
    (next: ThemeChoice) => {
      setLocalChoice(next);
      cache(next);
      if (update) {
        update({ theme: next }).catch((error: unknown) => {
          console.error("The theme could not be saved.", error);
        });
      }
    },
    [update],
  );

  const value = useMemo(() => ({ choice, theme, setChoice }), [choice, theme, setChoice]);
  return <ThemeContext value={value}>{children}</ThemeContext>;
}
