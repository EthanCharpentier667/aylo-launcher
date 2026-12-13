import { Star } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { useNavigate } from "react-router";
import { useNewProject } from "@/app/new-project-context";
import { useSettings } from "@/app/settings-context";
import { Banner } from "@/components/ui/Banner";
import { Button } from "@/components/ui/Button";
import { Skeleton } from "@/components/ui/Skeleton";
import { useToast } from "@/components/ui/toast-context";
import { JobStatus } from "@/features/installs/JobStatus";
import { t } from "@/i18n";
import { getCatalog, type EngineRelease } from "@/lib/catalog";
import { cn } from "@/lib/cn";
import { pickFolder } from "@/lib/commands";
import { formatBytes } from "@/lib/format";
import { listInstalled } from "@/lib/install";
import { dismissInstall, startInstall, useInstallJobs } from "@/lib/install-jobs";
import { CommandError } from "@/lib/ipc";
import { addProject } from "@/lib/projects";

const STEPS = 3;

/** What the engine step knows: the installed versions, and the latest that can be installed. */
type EngineState =
  | { status: "loading" }
  | { status: "installed"; version: string }
  | { status: "available"; release: EngineRelease }
  | { status: "none" }
  | { status: "offline" }
  | { status: "error"; message: string };

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function useEngineState(): { engine: EngineState; retry: () => void } {
  const [engine, setEngine] = useState<EngineState>({ status: "loading" });
  const [generation, setGeneration] = useState(0);

  useEffect(() => {
    let active = true;
    const settle = (next: EngineState) => {
      if (active) setEngine(next);
    };
    listInstalled()
      .then(async (installed) => {
        const first = installed[0];
        if (first) {
          settle({ status: "installed", version: first.version });
          return;
        }
        const catalog = await getCatalog(false);
        const release = catalog.releases.find((r) => r.asset);
        if (release) settle({ status: "available", release });
        else if (catalog.problem?.kind === "offline") settle({ status: "offline" });
        else if (catalog.problem) settle({ status: "error", message: catalog.problem.message });
        else settle({ status: "none" });
      })
      .catch((error: unknown) => {
        settle(
          error instanceof CommandError && error.kind === "offline"
            ? { status: "offline" }
            : { status: "error", message: messageOf(error) },
        );
      });
    return () => {
      active = false;
    };
  }, [generation]);

  return {
    engine,
    retry: () => {
      setEngine({ status: "loading" });
      setGeneration((n) => n + 1);
    },
  };
}

function Steps({ step }: { step: number }) {
  return (
    <div className="flex items-center gap-3">
      <div className="flex gap-1.5" aria-hidden>
        {Array.from({ length: STEPS }, (_, i) => (
          <span
            key={i}
            className={cn(
              "h-1 w-6 rounded-full transition-colors duration-200",
              i <= step ? "bg-accent" : "bg-border-strong",
            )}
          />
        ))}
      </div>
      <span className="text-xs text-muted">
        {t("welcome.step", { step: step + 1, total: STEPS })}
      </span>
    </div>
  );
}

function Step({
  title,
  icon,
  children,
  actions,
}: {
  title: string;
  icon?: ReactNode;
  children: ReactNode;
  actions: ReactNode;
}) {
  return (
    <section aria-labelledby="welcome-title" className="flex flex-col gap-6">
      {icon}
      <div className="flex flex-col gap-2">
        <h1
          id="welcome-title"
          tabIndex={-1}
          className="text-2xl font-semibold text-text outline-none"
        >
          {title}
        </h1>
        <div className="flex flex-col gap-3 text-sm text-muted">{children}</div>
      </div>
      <div className="flex flex-wrap items-center gap-3">{actions}</div>
    </section>
  );
}

/** The first run: welcome, install the engine, make a first game (docs/design.md, First run). */
export function WelcomePage() {
  const navigate = useNavigate();
  const { update } = useSettings();
  const { toast } = useToast();
  const { openNewProject } = useNewProject();
  const jobs = useInstallJobs();
  const { engine, retry } = useEngineState();
  const [step, setStep] = useState(0);
  const [error, setError] = useState<string | null>(null);

  // Each step moves the focus to its title, so a screen reader reads it and Tab starts from the top.
  useEffect(() => {
    document.getElementById("welcome-title")?.focus();
  }, [step]);

  const markDone = () => {
    update({ firstRunDone: true }).catch((e: unknown) => {
      toast({ title: t("welcome.saveError", { message: messageOf(e) }), tone: "danger" });
    });
  };

  const finish = () => {
    markDone();
    void navigate("/projects");
  };

  const install = (version: string) => {
    startInstall(version).catch(() => {
      // The failure stays on the job, which shows it with Retry.
    });
  };

  const createProject = () => {
    markDone();
    openNewProject({ template: "star_catcher" });
  };

  const addExisting = () => {
    setError(null);
    pickFolder(t("projects.addTitle"))
      .then(async (path) => {
        if (!path) return;
        const project = await addProject(path);
        toast({ title: t("projects.added", { name: project.name }), tone: "success" });
        finish();
      })
      .catch((e: unknown) => {
        setError(messageOf(e));
      });
  };

  const release = engine.status === "available" ? engine.release : null;
  const job = release ? jobs.get(release.version) : undefined;

  return (
    <div className="flex h-dvh min-h-0 flex-col bg-bg text-text">
      <header className="flex items-center justify-between px-8 pt-6">
        <Steps step={step} />
        <Button variant="ghost" size="sm" onClick={finish}>
          {t("welcome.skip")}
        </Button>
      </header>

      <main className="flex min-h-0 flex-1 items-center justify-center overflow-y-auto px-8 py-6">
        <div className="w-full max-w-md">
          {step === 0 && (
            <Step
              title={t("welcome.hello.title")}
              icon={<Star aria-hidden className="size-10 fill-accent text-accent" />}
              actions={
                <Button
                  variant="primary"
                  size="lg"
                  onClick={() => {
                    setStep(1);
                  }}
                >
                  {t("welcome.hello.start")}
                </Button>
              }
            >
              <p>{t("welcome.hello.body")}</p>
            </Step>
          )}

          {step === 1 && (
            <Step
              title={
                engine.status === "installed"
                  ? t("welcome.engine.readyTitle")
                  : t("welcome.engine.title")
              }
              actions={
                release && !job ? (
                  <>
                    <Button
                      variant="primary"
                      size="lg"
                      onClick={() => {
                        install(release.version);
                        setStep(2);
                      }}
                    >
                      {t("welcome.engine.install", { version: release.version })}
                    </Button>
                    <Button
                      variant="ghost"
                      onClick={() => {
                        setStep(2);
                      }}
                    >
                      {t("welcome.engine.later")}
                    </Button>
                  </>
                ) : (
                  <Button
                    variant="primary"
                    size="lg"
                    disabled={engine.status === "loading"}
                    onClick={() => {
                      setStep(2);
                    }}
                  >
                    {t("welcome.continue")}
                  </Button>
                )
              }
            >
              {engine.status === "loading" && (
                <>
                  <Skeleton className="h-4 w-4/5" />
                  <Skeleton className="h-4 w-3/5" />
                </>
              )}
              {engine.status === "installed" && (
                <p>{t("welcome.engine.installed", { version: engine.version })}</p>
              )}
              {release && (
                <>
                  <p>
                    {t("welcome.engine.body", {
                      version: release.version,
                      size: formatBytes(release.asset?.size ?? 0),
                    })}
                  </p>
                  {job && (
                    <JobStatus
                      version={release.version}
                      job={job}
                      onRetry={(version) => {
                        dismissInstall(version);
                        install(version);
                      }}
                    />
                  )}
                </>
              )}
              {engine.status === "none" && <p>{t("welcome.engine.none")}</p>}
              {engine.status === "offline" && (
                <Banner
                  tone="offline"
                  action={
                    <Button size="sm" onClick={retry}>
                      {t("welcome.retry")}
                    </Button>
                  }
                >
                  {t("welcome.engine.offline")}
                </Banner>
              )}
              {engine.status === "error" && (
                <Banner
                  tone="danger"
                  action={
                    <Button size="sm" onClick={retry}>
                      {t("welcome.retry")}
                    </Button>
                  }
                >
                  {t("welcome.engine.error", { message: engine.message })}
                </Banner>
              )}
            </Step>
          )}

          {step === 2 && (
            <Step
              title={t("welcome.project.title")}
              actions={
                <>
                  <Button variant="primary" size="lg" onClick={createProject}>
                    {t("welcome.project.create")}
                  </Button>
                  <Button variant="secondary" size="lg" onClick={addExisting}>
                    {t("welcome.project.add")}
                  </Button>
                </>
              }
            >
              <p>{t("welcome.project.body")}</p>
              {release && job && (
                <JobStatus
                  version={release.version}
                  job={job}
                  onRetry={(version) => {
                    dismissInstall(version);
                    install(version);
                  }}
                />
              )}
              {error && (
                <p role="alert" className="text-danger">
                  {error}
                </p>
              )}
            </Step>
          )}
        </div>
      </main>
    </div>
  );
}
