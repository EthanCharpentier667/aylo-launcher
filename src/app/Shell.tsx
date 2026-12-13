import { useEffect, useRef } from "react";
import { Navigate, Route, Routes, useLocation, useNavigate } from "react-router";
import { Banner } from "@/components/ui/Banner";
import { Button } from "@/components/ui/Button";
import { useToast } from "@/components/ui/toast-context";
import { InstallsPage } from "@/features/installs/InstallsPage";
import { LearnPage } from "@/features/learn/LearnPage";
import { FailedStarts } from "@/features/projects/FailedStarts";
import { ProjectsPage } from "@/features/projects/ProjectsPage";
import { SettingsPage } from "@/features/settings/SettingsPage";
import { WelcomePage } from "@/features/welcome/WelcomePage";
import { t } from "@/i18n";
import { WELCOME_PATH, screenOf, screens } from "./routes";
import { useSettings } from "./settings-context";
import { Sidebar } from "./Sidebar";
import { NewProjectProvider } from "./NewProjectProvider";
import { useShortcuts } from "./useShortcuts";

/** Saves the screen on show, so the launcher reopens on it. */
function useRememberScreen() {
  const { pathname } = useLocation();
  const { state, update } = useSettings();
  const { toast } = useToast();
  const saved = state.status === "ready" ? state.settings.lastScreen : null;
  const warned = useRef(false);

  useEffect(() => {
    const screen = screenOf(pathname);
    if (!screen || saved === null || screen === saved) return;
    update({ lastScreen: screen }).catch(() => {
      if (warned.current) return;
      warned.current = true;
      toast({ title: t("settings.saveScreenError"), tone: "danger" });
    });
  }, [pathname, saved, update, toast]);
}

/** The window: the sidebar, the current screen, and the global shortcuts. */
export function Shell() {
  const navigate = useNavigate();
  const { pathname } = useLocation();
  const { state, reload } = useSettings();
  useRememberScreen();
  // The welcome is a short path of its own: Skip leaves it, the screen shortcuts do not.
  useShortcuts(
    (pathname === WELCOME_PATH ? [] : screens).map(({ path, keys }) => ({
      keys,
      run: () => {
        void navigate(path);
      },
    })),
  );

  return (
    <NewProjectProvider>
      {pathname === WELCOME_PATH ? (
        <WelcomePage />
      ) : (
        <div className="flex h-dvh min-h-0 bg-bg text-text">
          <Sidebar />
          <main className="flex min-w-0 flex-1 flex-col">
            {state.status === "error" && (
              <div className="px-6 pt-4">
                <Banner
                  tone="danger"
                  action={
                    <Button size="sm" onClick={reload}>
                      {t("settings.retry")}
                    </Button>
                  }
                >
                  {t("settings.loadError", { message: state.error.message })}
                </Banner>
              </div>
            )}
            <Routes>
              <Route path="/projects" element={<ProjectsPage />} />
              <Route path="/installs" element={<InstallsPage />} />
              <Route path="/learn" element={<LearnPage />} />
              <Route path="/settings" element={<SettingsPage />} />
              <Route path="*" element={<Navigate to="/projects" replace />} />
            </Routes>
          </main>
          <FailedStarts />
        </div>
      )}
    </NewProjectProvider>
  );
}
