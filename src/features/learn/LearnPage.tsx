import { BookOpen, ExternalLink, Gamepad2, HardDrive } from "lucide-react";
import { useState, type ReactNode } from "react";
import { useNavigate } from "react-router";
import { useNewProject } from "@/app/new-project-context";
import { Page } from "@/app/Page";
import { useSettings } from "@/app/settings-context";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { Skeleton } from "@/components/ui/Skeleton";
import { useInstalled } from "@/features/installs/useInstallsData";
import { t } from "@/i18n";
import { openUrl } from "@/lib/commands";
import { openManual } from "@/lib/launch";

export const MANUAL_URL = "https://ethancharpentier667.github.io/Aylo-Engine/";

/** The manual's pages a newcomer needs first (docs/engine-contract.md, The manual). */
const KEY_PAGES = ["getting-started", "quickstart", "engine-calls", "editor"] as const;

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function Block({
  icon,
  title,
  children,
  action,
  extra,
}: {
  icon: ReactNode;
  title: string;
  children: ReactNode;
  action?: ReactNode;
  /** Below the header, the full width of the card. */
  extra?: ReactNode;
}) {
  return (
    <Card className="flex flex-col gap-4 p-4">
      <div className="flex items-start gap-3">
        <span aria-hidden className="mt-0.5 text-accent [&_svg]:size-5">
          {icon}
        </span>
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <h2 className="text-sm font-semibold text-text">{title}</h2>
          <div className="text-sm text-muted">{children}</div>
        </div>
        {action && <div className="shrink-0">{action}</div>}
      </div>
      {extra}
    </Card>
  );
}

/** The manual, online and offline, and the Quickstart game (docs/design.md, Learn). */
export function LearnPage() {
  const navigate = useNavigate();
  const { openNewProject } = useNewProject();
  const { state } = useSettings();
  const installed = useInstalled();
  const [error, setError] = useState<string | null>(null);

  const open = (url: string) => {
    setError(null);
    openUrl(url).catch((e: unknown) => {
      setError(messageOf(e));
    });
  };

  const defaultVersion = state.status === "ready" ? state.settings.defaultEngine : null;
  const engines = installed.state.status === "ready" ? installed.state.data : null;
  const local = engines?.find((e) => e.version === defaultVersion) ?? engines?.[0];

  let offline: ReactNode;
  if (installed.state.status === "loading") {
    offline = <Skeleton className="h-4 w-3/4" />;
  } else if (!local) {
    offline = (
      <p>
        {t("learn.offline.noEngine")}{" "}
        <Button
          variant="ghost"
          size="sm"
          onClick={() => {
            void navigate("/installs");
          }}
        >
          {t("learn.offline.toInstalls")}
        </Button>
      </p>
    );
  } else if (!local.hasManual) {
    offline = <p>{t("learn.offline.none", { version: local.version })}</p>;
  } else {
    offline = <p>{t("learn.offline.body", { version: local.version })}</p>;
  }

  return (
    <Page title={t("page.learn.title")}>
      <div className="flex max-w-2xl flex-col gap-4 pt-1">
        <Block
          icon={<BookOpen />}
          title={t("learn.manual.title")}
          extra={
            <ul className="grid grid-cols-2 gap-2">
              {KEY_PAGES.map((page) => (
                <li key={page}>
                  <button
                    type="button"
                    onClick={() => {
                      open(`${MANUAL_URL}${page}/`);
                    }}
                    className="flex w-full flex-col items-start gap-0.5 rounded-control border border-border px-3 py-2 text-left transition-colors duration-150 hover:bg-hover focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none"
                  >
                    <span className="text-sm text-text">{t(`learn.page.${page}`)}</span>
                    <span className="text-xs text-muted">
                      {t(`learn.page.${page}.description`)}
                    </span>
                  </button>
                </li>
              ))}
            </ul>
          }
          action={
            <Button
              variant="primary"
              icon={<ExternalLink />}
              onClick={() => {
                open(MANUAL_URL);
              }}
            >
              {t("learn.manual.open")}
            </Button>
          }
        >
          <p>{t("learn.manual.body")}</p>
        </Block>

        <Block
          icon={<HardDrive />}
          title={t("learn.offline.title")}
          action={
            local?.hasManual ? (
              <Button
                onClick={() => {
                  setError(null);
                  openManual(local.version).catch((e: unknown) => {
                    setError(messageOf(e));
                  });
                }}
              >
                {t("learn.offline.open")}
              </Button>
            ) : undefined
          }
        >
          {offline}
        </Block>

        <Block
          icon={<Gamepad2 />}
          title={t("learn.quickstart.title")}
          action={
            <Button
              onClick={() => {
                openNewProject({ template: "star_catcher" });
              }}
            >
              {t("learn.quickstart.create")}
            </Button>
          }
        >
          <p>{t("learn.quickstart.body")}</p>
        </Block>

        {error && (
          <p role="alert" className="text-sm text-danger">
            {error}
          </p>
        )}
      </div>
    </Page>
  );
}
