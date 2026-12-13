import { useState, type ReactNode } from "react";
import { Download, RefreshCw } from "lucide-react";
import { Page } from "@/app/Page";
import { useSettings } from "@/app/settings-context";
import { Banner } from "@/components/ui/Banner";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { EmptyState } from "@/components/ui/EmptyState";
import { IconButton } from "@/components/ui/IconButton";
import { Skeleton } from "@/components/ui/Skeleton";
import { useToast } from "@/components/ui/toast-context";
import { t } from "@/i18n";
import { formatBytes, formatDateTime } from "@/lib/format";
import type { CommandError } from "@/lib/ipc";
import { setDefaultEngine, uninstallEngine, type InstalledEngine } from "@/lib/install";
import { startInstall, useInstallJobs } from "@/lib/install-jobs";
import { openManual, revealInFolder } from "@/lib/launch";
import { listProjects } from "@/lib/projects";
import { AvailableRow } from "./AvailableRow";
import { channelOf } from "./channel";
import { InstalledRow } from "./InstalledRow";
import { useCatalog, useInstalled } from "./useInstallsData";

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function SkeletonRows({ count, label }: { count: number; label: string }) {
  return (
    <ul aria-busy="true" aria-label={label} className="divide-y divide-border">
      {Array.from({ length: count }, (_, i) => (
        <li key={i} className="flex items-center gap-3 px-4 py-3">
          <Skeleton className="h-4 w-40" />
          <Skeleton className="h-4 w-14" />
          <Skeleton className="ml-auto h-7 w-20" />
        </li>
      ))}
    </ul>
  );
}

function ErrorInPlace({
  text,
  error,
  onRetry,
}: {
  text: string;
  error: CommandError;
  onRetry: () => void;
}) {
  const [copied, setCopied] = useState(false);
  return (
    <Banner
      tone="danger"
      action={
        <div className="flex gap-2">
          <Button
            size="sm"
            variant="ghost"
            onClick={() => {
              void navigator.clipboard.writeText(`${error.kind}: ${error.message}`).then(() => {
                setCopied(true);
              });
            }}
          >
            {copied ? t("installs.copied") : t("installs.copyDetails")}
          </Button>
          <Button size="sm" onClick={onRetry}>
            {t("installs.retry")}
          </Button>
        </div>
      }
    >
      {text}
    </Banner>
  );
}

function Section({ id, title, children }: { id: string; title: string; children: ReactNode }) {
  return (
    <section aria-labelledby={id} className="flex flex-col gap-3">
      <h2 id={id} className="text-sm font-semibold text-muted">
        {title}
      </h2>
      {children}
    </section>
  );
}

/** The engine versions: the installed ones, then those that can be installed (docs/design.md, Installs). */
export function InstallsPage() {
  const { state: settingsState, update: updateSettings } = useSettings();
  const settings = settingsState.status === "ready" ? settingsState.settings : null;
  const channelsKey = settings ? `${settings.channels.preview}-${settings.channels.nightly}` : "";
  const defaultEngine = settings?.defaultEngine ?? null;

  const catalog = useCatalog(channelsKey);
  const installed = useInstalled();
  const jobs = useInstallJobs();
  const { toast } = useToast();

  const [rowErrors, setRowErrors] = useState<ReadonlyMap<string, string>>(new Map());
  const [uninstalling, setUninstalling] = useState<{
    engine: InstalledEngine;
    projects: string[];
  } | null>(null);

  const setRowError = (version: string, text: string | null) => {
    setRowErrors((current) => {
      const next = new Map(current);
      if (text) next.set(version, text);
      else next.delete(version);
      return next;
    });
  };

  const releases = catalog.state.status === "ready" ? catalog.state.data.releases : [];
  const installedList = installed.state.status === "ready" ? installed.state.data : [];
  const installedVersions = new Set(installedList.map((e) => e.version));
  const channels = new Map(releases.map((r) => [r.version, r.channel]));
  const available = releases.filter((r) => !installedVersions.has(r.version));
  const primaryVersion = available.find((r) => r.asset)?.version;

  const install = (version: string) => {
    startInstall(version).then(
      (engine) => {
        if (!engine) return;
        toast({
          title: t("installs.done", { version }),
          ...(installedVersions.size === 0 ? { description: t("installs.doneDefault") } : {}),
          tone: "success",
        });
      },
      () => {
        // The failure stays on the version's row, with Retry.
      },
    );
  };

  const askUninstall = (engine: InstalledEngine) => {
    setRowError(engine.version, null);
    listProjects().then(
      (projects) => {
        setUninstalling({
          engine,
          projects: projects.filter((p) => p.engine === engine.version).map((p) => p.name),
        });
      },
      () => {
        setUninstalling({ engine, projects: [] });
      },
    );
  };

  const rowAction = (version: string, action: Promise<unknown>) => {
    setRowError(version, null);
    action.catch((error: unknown) => {
      setRowError(version, t("installs.actionError", { message: message(error) }));
    });
  };

  const stale =
    catalog.state.status === "ready" && catalog.state.data.stale ? catalog.state.data : null;

  return (
    <Page
      title={t("page.installs.title")}
      actions={
        <IconButton
          label={t("installs.refresh")}
          icon={
            <RefreshCw className={catalog.refreshing ? "motion-safe:animate-spin" : undefined} />
          }
          disabled={catalog.refreshing}
          onClick={catalog.refresh}
        />
      }
    >
      <div className="flex flex-col gap-8 pt-2">
        {stale && (
          <Banner
            tone={stale.problem?.kind === "offline" ? "offline" : "warning"}
            action={
              <Button size="sm" onClick={catalog.refresh} loading={catalog.refreshing}>
                {t("installs.retry")}
              </Button>
            }
          >
            {stale.problem?.kind === "offline" || !stale.problem
              ? t("installs.offline", { time: formatDateTime(stale.fetchedAt) })
              : t("installs.stale", {
                  time: formatDateTime(stale.fetchedAt),
                  message: stale.problem.message,
                })}
          </Banner>
        )}

        <Section id="installs-installed" title={t("installs.installed")}>
          {installed.state.status === "loading" && (
            <Card>
              <SkeletonRows count={1} label={t("installs.loadingInstalled")} />
            </Card>
          )}
          {installed.state.status === "error" && (
            <ErrorInPlace
              text={t("installs.installedError", { message: installed.state.error.message })}
              error={installed.state.error}
              onRetry={installed.reload}
            />
          )}
          {installed.state.status === "ready" &&
            (installedList.length === 0 ? (
              <Card>
                <EmptyState
                  icon={<Download />}
                  title={t("installs.emptyInstalled.title")}
                  description={t("installs.emptyInstalled.description")}
                />
              </Card>
            ) : (
              <Card>
                <ul className="divide-y divide-border">
                  {installedList.map((engine) => (
                    <InstalledRow
                      key={engine.version}
                      engine={engine}
                      channel={channels.get(engine.version) ?? channelOf(engine.version)}
                      isDefault={engine.version === defaultEngine}
                      error={rowErrors.get(engine.version) ?? null}
                      onMakeDefault={(version) => {
                        rowAction(version, setDefaultEngine(version));
                      }}
                      onShowInFolder={(e) => {
                        rowAction(e.version, revealInFolder(e.path));
                      }}
                      onOpenManual={(version) => {
                        rowAction(version, openManual(version));
                      }}
                      onUninstall={askUninstall}
                    />
                  ))}
                </ul>
              </Card>
            ))}
        </Section>

        <Section id="installs-available" title={t("installs.available")}>
          {catalog.state.status === "loading" && (
            <Card>
              <SkeletonRows count={3} label={t("installs.loadingCatalog")} />
            </Card>
          )}
          {catalog.state.status === "error" && (
            <ErrorInPlace
              text={t("installs.catalogError", { message: catalog.state.error.message })}
              error={catalog.state.error}
              onRetry={catalog.refresh}
            />
          )}
          {catalog.state.status === "ready" &&
            (available.length === 0 ? (
              <div className="flex items-center gap-4">
                <p className="flex-1 text-sm text-muted">
                  {settings && !settings.channels.nightly
                    ? t("installs.emptyAvailableNightly")
                    : t("installs.emptyAvailable")}
                </p>
                {settings && !settings.channels.nightly && (
                  <Button
                    size="sm"
                    onClick={() => {
                      void updateSettings({
                        channels: { ...settings.channels, nightly: true },
                      }).catch(() => undefined);
                    }}
                  >
                    {t("installs.showNightly")}
                  </Button>
                )}
              </div>
            ) : (
              <Card>
                <ul className="divide-y divide-border">
                  {available.map((release) => (
                    <AvailableRow
                      key={release.version}
                      release={release}
                      job={jobs.get(release.version)}
                      primary={release.version === primaryVersion}
                      onInstall={install}
                    />
                  ))}
                </ul>
              </Card>
            ))}
        </Section>
      </div>

      {uninstalling && (
        <ConfirmDialog
          open
          onOpenChange={(open) => {
            if (!open) setUninstalling(null);
          }}
          title={t("installs.confirm.title", { version: uninstalling.engine.version })}
          description={t("installs.confirm.description", {
            version: uninstalling.engine.version,
            size: formatBytes(uninstalling.engine.sizeBytes),
          })}
          confirmLabel={t("installs.confirm.action", { version: uninstalling.engine.version })}
          onConfirm={async () => {
            const { version } = uninstalling.engine;
            try {
              await uninstallEngine(version);
              toast({ title: t("installs.uninstalled", { version }), tone: "success" });
            } catch (error: unknown) {
              setRowError(
                version,
                t("installs.uninstallError", { version, message: message(error) }),
              );
            }
          }}
        >
          {uninstalling.projects.length > 0 && (
            <div className="flex flex-col gap-2 text-sm">
              <p className="text-text">
                {t("installs.confirm.projects", { version: uninstalling.engine.version })}
              </p>
              <ul className="list-disc pl-5 text-muted">
                {uninstalling.projects.map((name) => (
                  <li key={name}>{name}</li>
                ))}
              </ul>
            </div>
          )}
        </ConfirmDialog>
      )}
    </Page>
  );
}
