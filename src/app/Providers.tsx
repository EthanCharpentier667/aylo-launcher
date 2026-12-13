import type { ReactNode } from "react";
import { ToastProvider } from "@/components/ui/Toasts";
import { TooltipProvider } from "@/components/ui/Tooltip";
import { AppStatusProvider } from "./AppStatusProvider";
import { SettingsProvider } from "./SettingsProvider";
import { ThemeProvider } from "./ThemeProvider";

/** Everything the screens rely on: the settings, the theme, tooltips, toasts and the app status. */
export function Providers({ children }: { children: ReactNode }) {
  return (
    <SettingsProvider>
      <ThemeProvider>
        <TooltipProvider>
          <ToastProvider>
            <AppStatusProvider>{children}</AppStatusProvider>
          </ToastProvider>
        </TooltipProvider>
      </ThemeProvider>
    </SettingsProvider>
  );
}
