import { useEffect, useState, type ReactNode } from "react";
import { useNavigate } from "react-router";
import { Page } from "@/app/Page";
import { WELCOME_PATH } from "@/app/routes";
import { useSettings } from "@/app/settings-context";
import { Banner } from "@/components/ui/Banner";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { Select } from "@/components/ui/Select";
import { Skeleton } from "@/components/ui/Skeleton";
import { Switch } from "@/components/ui/Switch";
import { useToast } from "@/components/ui/toast-context";
import { useInstalled } from "@/features/installs/useInstallsData";
import { t } from "@/i18n";
import { openLogs, openUrl, pickFolder, ping } from "@/lib/commands";
import { formatBytes } from "@/lib/format";
import {
  getAppPaths,
  resetLauncher,
  setEnginesDir,
  type AppPaths,
  type Settings,
  type ThemeSetting,
} from "@/lib/settings";
import { EnginesFolderDialog } from "./EnginesFolderDialog";
import { LicensesDialog } from "./LicensesDialog";
import { LINKS } from "./links";

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  const id = `settings-${title.toLowerCase().replace(/\W+/g, "-")}`;
  return (
    <section aria-labelledby={id} className="flex flex-col gap-2">
      <h2 id={id} className="text-sm font-semibold text-text">
        {title}
      </h2>
      <Card className="divide-y divide-border p-0">{children}</Card>
    </section>
  );
}

function Row({
  label,
  description,
  control,
  error,
}: {
  label: string;
  description?: ReactNode;
  control: ReactNode;
  error?: string | null | undefined;
}) {
  return (
    <div className="flex flex-col gap-2 px-4 py-3">
      <div className="flex items-center justify-between gap-4">
        <div className="flex min-w-0 flex-col gap-0.5">
          <span className="text-sm text-text">{label}</span>
          {description && <div className="min-w-0 text-xs text-muted">{description}</div>}
        </div>
        <div className="flex shrink-0 items-center gap-2">{control}</div>
      </div>
      {error && (
        <p role="alert" className="text-xs text-danger">
          {error}
        </p>
      )}
    </div>
  );
}

function Path({ path }: { path: string | undefined }) {
  if (!path) return <Skeleton className="h-3.5 w-48" />;
  return (
    <span className="block truncate font-mono" title={path}>
      {path}
    </span>
  );
}

/** The resolved folders, read again whenever the settings change. */
function usePaths(settings: Settings | null): AppPaths | null {
  const [paths, setPaths] = useState<AppPaths | null>(null);
  const projectsDir = settings?.projectsDir;
  const enginesDir = settings?.enginesDir;
  useEffect(() => {
    let active = true;
    getAppPaths().then(
      (p) => {
        if (active) setPaths(p);
      },
      () => undefined,
    );
    return () => {
      active = false;
    };
  }, [projectsDir, enginesDir]);
  return paths;
}

/** Where things go and what is shown (docs/design.md, Settings). */
export function SettingsPage() {
  const navigate = useNavigate();
  const { toast } = useToast();
  const { state, update } = useSettings();
  const settings = state.status === "ready" ? state.settings : null;
  const paths = usePaths(settings);
  const installed = useInstalled();
  const [version, setVersion] = useState<string | null>(null);
  const [errors, setErrors] = useState<Partial<Record<string, string>>>({});
  const [enginesTarget, setEnginesTarget] = useState<{ dir: string | null } | null>(null);
  const [confirmReset, setConfirmReset] = useState(false);
  const [licenses, setLicenses] = useState(false);

  useEffect(() => {
    let active = true;
    ping().then(
      (pong) => {
        if (active) setVersion(pong.version);
      },
      () => undefined,
    );
    return () => {
      active = false;
    };
  }, []);

  const fail = (key: string) => (error: unknown) => {
    setErrors((e) => ({ ...e, [key]: messageOf(error) }));
  };
  const clear = (key: string) => {
    setErrors((e) => ({ ...e, [key]: undefined }));
  };

  if (!settings) {
    return (
      <Page title={t("page.settings.title")}>
        <div className="flex max-w-2xl flex-col gap-3">
          <Skeleton className="h-24" />
          <Skeleton className="h-24" />
        </div>
      </Page>
    );
  }

  const engines = installed.state.status === "ready" ? installed.state.data : null;
  const enginesSize = engines?.reduce((sum, e) => sum + e.sizeBytes, 0) ?? 0;

  const changeProjectsDir = () => {
    clear("projects");
    pickFolder(t("settings.projectsDir.pick"), paths?.projectsDir).then((dir) => {
      if (dir) update({ projectsDir: dir }).catch(fail("projects"));
    }, fail("projects"));
  };

  const changeEnginesDir = (dir: string | null) => {
    clear("engines");
    if (engines && engines.length > 0) {
      setEnginesTarget({ dir });
      return;
    }
    setEnginesDir(dir, false).catch(fail("engines"));
  };

  const pickEnginesDir = () => {
    pickFolder(t("settings.enginesDir.pick"), paths?.enginesDir).then((dir) => {
      if (dir && dir !== paths?.enginesDir) changeEnginesDir(dir);
    }, fail("engines"));
  };

  const setChannel = (channel: "preview" | "nightly", on: boolean) => {
    clear("channels");
    update({ channels: { ...settings.channels, [channel]: on } }).catch(fail("channels"));
  };

  const open = (key: string, url: string) => {
    clear(key);
    openUrl(url).catch(fail(key));
  };

  return (
    <Page title={t("page.settings.title")}>
      <div className="flex max-w-2xl flex-col gap-6 pt-1">
        <Section title={t("settings.general")}>
          <Row
            label={t("settings.theme")}
            control={
              <Select
                value={settings.theme}
                onValueChange={(theme) => {
                  clear("theme");
                  update({ theme: theme as ThemeSetting }).catch(fail("theme"));
                }}
                options={[
                  { value: "system", label: t("settings.theme.system") },
                  { value: "light", label: t("settings.theme.light") },
                  { value: "dark", label: t("settings.theme.dark") },
                ]}
                className="w-36"
              />
            }
            error={errors.theme}
          />
          <Row
            label={t("settings.projectsDir")}
            description={<Path path={paths?.projectsDir} />}
            control={
              <>
                {settings.projectsDir && (
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => {
                      clear("projects");
                      update({ projectsDir: null }).catch(fail("projects"));
                    }}
                  >
                    {t("settings.useDefault")}
                  </Button>
                )}
                <Button size="sm" onClick={changeProjectsDir}>
                  {t("settings.change")}
                </Button>
              </>
            }
            error={errors.projects}
          />
          <Row
            label={t("settings.welcome")}
            description={t("settings.welcome.description")}
            control={
              <Button
                size="sm"
                onClick={() => {
                  void navigate(WELCOME_PATH);
                }}
              >
                {t("welcome.reopen")}
              </Button>
            }
          />
        </Section>

        <Section title={t("settings.engines")}>
          <Row
            label={t("settings.enginesDir")}
            description={
              <>
                <Path path={paths?.enginesDir} />
                {engines && (
                  <span>
                    {t(
                      engines.length === 1
                        ? "settings.enginesDir.size.one"
                        : "settings.enginesDir.size.other",
                      {
                        count: engines.length,
                        size: formatBytes(enginesSize),
                      },
                    )}
                  </span>
                )}
              </>
            }
            control={
              <>
                {settings.enginesDir && (
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => {
                      changeEnginesDir(null);
                    }}
                  >
                    {t("settings.useDefault")}
                  </Button>
                )}
                <Button size="sm" onClick={pickEnginesDir}>
                  {t("settings.change")}
                </Button>
              </>
            }
            error={errors.engines}
          />
          <div className="flex flex-col gap-3 px-4 py-3">
            <Switch
              checked={settings.channels.preview}
              onCheckedChange={(on) => {
                setChannel("preview", on);
              }}
              label={t("settings.channels.preview")}
              description={t("settings.channels.preview.description")}
            />
            <Switch
              checked={settings.channels.nightly}
              onCheckedChange={(on) => {
                setChannel("nightly", on);
              }}
              label={t("settings.channels.nightly")}
              description={t("settings.channels.nightly.description")}
            />
            {errors.channels && (
              <p role="alert" className="text-xs text-danger">
                {errors.channels}
              </p>
            )}
          </div>
        </Section>

        <Section title={t("settings.advanced")}>
          <Row
            label={t("settings.logs")}
            description={<Path path={paths?.logsDir} />}
            control={
              <Button
                size="sm"
                onClick={() => {
                  clear("logs");
                  openLogs().catch(fail("logs"));
                }}
              >
                {t("settings.logs.open")}
              </Button>
            }
            error={errors.logs}
          />
          <Row
            label={t("settings.reset")}
            description={t("settings.reset.description")}
            control={
              <Button
                variant="danger"
                size="sm"
                onClick={() => {
                  clear("reset");
                  setConfirmReset(true);
                }}
              >
                {t("settings.reset.action")}
              </Button>
            }
            error={errors.reset}
          />
        </Section>

        <Section title={t("settings.about")}>
          <Row
            label={t("settings.about.version")}
            description={
              version ? t("nav.version", { version }) : <Skeleton className="h-3.5 w-20" />
            }
            control={
              <Button
                size="sm"
                onClick={() => {
                  setLicenses(true);
                }}
              >
                {t("settings.about.licenses")}
              </Button>
            }
          />
          <div className="flex flex-col gap-2 px-4 py-3">
            <div className="flex flex-wrap gap-2">
              {LINKS.map((link) => (
                <Button
                  key={link.id}
                  variant="ghost"
                  size="sm"
                  onClick={() => {
                    open("links", link.url);
                  }}
                >
                  {t(`settings.link.${link.id}`)}
                </Button>
              ))}
            </div>
            {errors.links && (
              <p role="alert" className="text-xs text-danger">
                {errors.links}
              </p>
            )}
          </div>
        </Section>

        {state.status === "ready" && installed.state.status === "error" && (
          <Banner tone="danger">{installed.state.error.message}</Banner>
        )}
      </div>

      {enginesTarget && engines && paths && (
        <EnginesFolderDialog
          from={paths.enginesDir}
          to={enginesTarget.dir}
          count={engines.length}
          size={enginesSize}
          onClose={() => {
            setEnginesTarget(null);
          }}
        />
      )}

      <ConfirmDialog
        open={confirmReset}
        onOpenChange={setConfirmReset}
        title={t("settings.reset.confirm.title")}
        description={t("settings.reset.confirm.description")}
        confirmLabel={t("settings.reset.confirm.action")}
        tone="danger"
        onConfirm={async () => {
          try {
            await resetLauncher();
            toast({ title: t("settings.reset.done"), tone: "success" });
            void navigate(WELCOME_PATH);
          } catch (error) {
            setErrors((e) => ({ ...e, reset: messageOf(error) }));
          }
        }}
      />

      {licenses && (
        <LicensesDialog
          onClose={() => {
            setLicenses(false);
          }}
        />
      )}
    </Page>
  );
}
