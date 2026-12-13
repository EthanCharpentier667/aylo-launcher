import { BookOpen, FolderKanban, HardDriveDownload, Settings, Star } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { NavLink } from "react-router";
import { t, type MessageKey } from "@/i18n";
import { cn } from "@/lib/cn";
import { ping } from "@/lib/commands";
import { screens } from "./routes";
import { ariaShortcut, shortcutLabel } from "./shortcuts";
import { useAppStatus } from "./status-context";

const icons: Record<(typeof screens)[number]["screen"], ReactNode> = {
  projects: <FolderKanban aria-hidden />,
  installs: <HardDriveDownload aria-hidden />,
  learn: <BookOpen aria-hidden />,
  settings: <Settings aria-hidden />,
};

function NavItem({
  screen,
  path,
  keys,
  children,
}: {
  screen: (typeof screens)[number]["screen"];
  path: string;
  keys: string;
  children?: ReactNode;
}) {
  const label = t(`nav.${screen}` as MessageKey);
  return (
    <NavLink
      to={path}
      aria-keyshortcuts={ariaShortcut(keys)}
      title={`${label} (${shortcutLabel(keys)})`}
      className={({ isActive }) =>
        cn(
          "group flex h-8 items-center gap-2.5 rounded-control px-2.5 text-sm font-medium",
          "transition-colors duration-150 ease-out [&_svg]:size-4 [&_svg]:shrink-0",
          isActive
            ? "bg-hover text-text [&_svg]:text-accent-fg"
            : "text-muted hover:bg-hover/60 hover:text-text",
        )
      }
    >
      {icons[screen]}
      <span className="flex-1">{label}</span>
      {children}
    </NavLink>
  );
}

/** Projects, Installs and Learn; Settings and the launcher version at the bottom. */
export function Sidebar() {
  const { runningInstalls, updateReady } = useAppStatus();
  const [version, setVersion] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    ping().then(
      (pong) => {
        if (active) setVersion(pong.version);
      },
      () => {
        // The version is informative; the settings banner reports a backend that does not answer.
      },
    );
    return () => {
      active = false;
    };
  }, []);

  const [projects, installs, learn, settings] = screens;

  return (
    <aside className="flex w-56 shrink-0 flex-col border-r border-border bg-surface">
      <div className="flex h-14 items-center gap-2 px-4">
        <Star aria-hidden className="size-4 fill-accent text-accent" />
        <span className="text-lg font-semibold tracking-tight">{t("app.name")}</span>
      </div>
      <nav aria-label={t("nav.label")} className="flex flex-1 flex-col gap-0.5 px-2">
        <NavItem {...projects} />
        <NavItem {...installs}>
          {runningInstalls > 0 && (
            <span className="flex h-4.5 min-w-4.5 items-center justify-center rounded-full bg-accent px-1 text-xs font-semibold text-accent-text tabular-nums">
              <span aria-hidden>{runningInstalls}</span>
              <span className="sr-only">
                {t("nav.installsRunning", { count: runningInstalls })}
              </span>
            </span>
          )}
        </NavItem>
        <NavItem {...learn} />
      </nav>
      <div className="flex flex-col gap-1 border-t border-border px-2 py-2">
        <NavItem {...settings} />
        <div className="flex h-6 items-center gap-2 px-2.5 font-mono text-xs text-faint">
          {version && <span>{t("nav.version", { version })}</span>}
          {updateReady && (
            <span className="flex items-center gap-1.5">
              <span aria-hidden className="size-1.5 rounded-full bg-accent" />
              <span className="sr-only">{t("nav.updateReady")}</span>
            </span>
          )}
        </div>
      </div>
    </aside>
  );
}
