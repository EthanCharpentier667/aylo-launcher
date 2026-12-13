import { createContext, use } from "react";

/** What the user picked. `system` follows the OS. */
export type ThemeChoice = "dark" | "light" | "system";
/** What is shown. */
export type Theme = "dark" | "light";

/** Read by public/theme-init.js before the first paint, so the window never flashes the wrong theme. */
export const THEME_STORAGE_KEY = "aylo.theme";

export interface ThemeContextValue {
  choice: ThemeChoice;
  theme: Theme;
  setChoice: (choice: ThemeChoice) => void;
}

export const ThemeContext = createContext<ThemeContextValue | null>(null);

export function useTheme(): ThemeContextValue {
  const value = use(ThemeContext);
  if (!value) throw new Error("useTheme must be used inside <ThemeProvider>.");
  return value;
}
