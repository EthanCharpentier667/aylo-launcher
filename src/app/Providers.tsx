import type { ReactNode } from "react";
import { ToastProvider } from "@/components/ui/Toasts";
import { TooltipProvider } from "@/components/ui/Tooltip";
import { SettingsProvider } from "./SettingsProvider";
import { ThemeProvider } from "./ThemeProvider";

/** Everything the screens rely on: the settings, the theme, tooltips and toasts. */
export function Providers({ children }: { children: ReactNode }) {
  return (
    <SettingsProvider>
      <ThemeProvider>
        <TooltipProvider>
          <ToastProvider>{children}</ToastProvider>
        </TooltipProvider>
      </ThemeProvider>
    </SettingsProvider>
  );
}
