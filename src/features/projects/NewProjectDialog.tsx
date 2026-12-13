import { useEffect, useRef, useState } from "react";
import { useNavigate } from "react-router";
import { useSettings } from "@/app/settings-context";
import { Banner } from "@/components/ui/Banner";
import { Button } from "@/components/ui/Button";
import { Checkbox } from "@/components/ui/Checkbox";
import { Dialog } from "@/components/ui/Dialog";
import { Field, Input } from "@/components/ui/Field";
import { Progress } from "@/components/ui/Progress";
import { Select } from "@/components/ui/Select";
import { Skeleton } from "@/components/ui/Skeleton";
import { useToast } from "@/components/ui/toast-context";
import { t } from "@/i18n";
import { getCatalog } from "@/lib/catalog";
import { cn } from "@/lib/cn";
import { pickFolder } from "@/lib/commands";
import { listInstalled, onEnginesChanged } from "@/lib/install";
import { startInstall, useInstallJobs } from "@/lib/install-jobs";
import { CommandError } from "@/lib/ipc";
import { openInEditor } from "@/lib/launch";
import { checkProjectName, createProject, listTemplates, type TemplateInfo } from "@/lib/projects";
import { getAppPaths } from "@/lib/settings";

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

type FieldErrors = Partial<Record<"name" | "location" | "engine" | "form", string>>;

function without(errors: FieldErrors, key: keyof FieldErrors): FieldErrors {
  return Object.fromEntries(Object.entries(errors).filter(([k]) => k !== key));
}

/** Where a creation error belongs: next to the field it is about. */
function placeError(error: unknown, location: string): FieldErrors {
  const message = messageOf(error);
  if (!(error instanceof CommandError)) return { form: message };
  if (error.kind === "not_found") return { engine: message };
  if (error.kind === "conflict") return { name: message };
  if (error.kind === "invalid_input") {
    return message.includes(location) ? { location: message } : { name: message };
  }
  return { form: message };
}

export interface NewProjectDialogProps {
  /** The template chosen first, when the chosen version has it. */
  template?: string | undefined;
  onClose: () => void;
}

/** Creates a game from a template of an installed engine (docs/design.md, New project). */
export function NewProjectDialog({ template: preferredTemplate, onClose }: NewProjectDialogProps) {
  const { state: settingsState } = useSettings();
  const settings = settingsState.status === "ready" ? settingsState.settings : null;
  const navigate = useNavigate();
  const { toast } = useToast();
  const jobs = useInstallJobs();
  const nameRef = useRef<HTMLInputElement>(null);

  const [versions, setVersions] = useState<string[] | null>(null);
  const [version, setVersion] = useState("");
  const [latest, setLatest] = useState<string | null | undefined>(undefined);
  const [templates, setTemplates] = useState<{ version: string; list: TemplateInfo[] } | null>(
    null,
  );
  const [template, setTemplate] = useState("");
  const [name, setName] = useState("");
  const [touched, setTouched] = useState(false);
  const [location, setLocation] = useState(settings?.projectsDir ?? "");
  // The last answer of the name check, for the name and location it was asked about.
  const [check, setCheck] = useState<{ key: string; path: string | null; error: string | null }>({
    key: "",
    path: null,
    error: null,
  });
  const [openAfter, setOpenAfter] = useState(true);
  const [errors, setErrors] = useState<FieldErrors>({});
  const [creating, setCreating] = useState(false);
  // Bumped when an engine is installed or removed, from here or elsewhere (an install started by the welcome).
  const [enginesGeneration, setEnginesGeneration] = useState(0);

  useEffect(() => {
    const unlisten = onEnginesChanged(() => {
      setEnginesGeneration((n) => n + 1);
    });
    return () => {
      void unlisten.then((stop) => {
        stop();
      });
    };
  }, []);

  // The installed versions, the default one first chosen; with none, the latest that can be installed.
  useEffect(() => {
    let active = true;
    listInstalled().then(
      (engines) => {
        if (!active) return;
        const list = engines.map((e) => e.version);
        setVersions(list);
        setVersion((current) => {
          if (current && list.includes(current)) return current;
          const preferred = settings?.defaultEngine;
          return preferred && list.includes(preferred) ? preferred : (list[0] ?? "");
        });
        if (list.length === 0) {
          getCatalog(false).then(
            (catalog) => {
              if (active) setLatest(catalog.releases.find((r) => r.asset)?.version ?? null);
            },
            () => {
              if (active) setLatest(null);
            },
          );
        }
      },
      (error: unknown) => {
        if (active) setErrors({ engine: messageOf(error) });
      },
    );
    return () => {
      active = false;
    };
  }, [settings?.defaultEngine, enginesGeneration]);

  // The default location: the projects folder of the settings.
  useEffect(() => {
    if (location) return;
    let active = true;
    getAppPaths().then(
      (paths) => {
        if (active) setLocation((current) => current || paths.projectsDir);
      },
      () => undefined,
    );
    return () => {
      active = false;
    };
  }, [location]);

  // The templates of the chosen version.
  useEffect(() => {
    if (!version) return;
    let active = true;
    listTemplates(version).then(
      (list) => {
        if (!active) return;
        setTemplates({ version, list });
        setTemplate((current) => {
          if (list.some((t) => t.id === current)) return current;
          return (list.find((t) => t.id === preferredTemplate) ?? list[0])?.id ?? "";
        });
      },
      (error: unknown) => {
        if (active) setErrors((e) => ({ ...e, engine: messageOf(error) }));
      },
    );
    return () => {
      active = false;
    };
  }, [version, preferredTemplate]);

  // The name, checked as it is typed, with the full path it would have.
  useEffect(() => {
    if (!location) return;
    let active = true;
    const key = `${location}\n${name}`;
    const timer = setTimeout(() => {
      checkProjectName(name, location).then(
        (path) => {
          if (active) setCheck({ key, path, error: null });
        },
        (error: unknown) => {
          if (active) setCheck({ key, path: null, error: messageOf(error) });
        },
      );
    }, 120);
    return () => {
      active = false;
      clearTimeout(timer);
    };
  }, [name, location]);

  const latestJob = latest ? jobs.get(latest) : undefined;
  const installLatest = () => {
    if (!latest) return;
    setErrors({});
    startInstall(latest).then(
      (engine) => {
        if (!engine) return;
        setVersions([engine.version]);
        setVersion(engine.version);
      },
      (error: unknown) => {
        setErrors({ engine: messageOf(error) });
      },
    );
  };

  const chooseLocation = () => {
    pickFolder(t("newProject.locationTitle"), location || undefined).then(
      (path) => {
        if (path) {
          setLocation(path);
          setErrors((e) => without(e, "location"));
        }
      },
      (error: unknown) => {
        setErrors((e) => ({ ...e, location: messageOf(error) }));
      },
    );
  };

  const checked = check.key === `${location}\n${name}` ? check : { path: null, error: null };

  const submit = (event: { preventDefault: () => void }) => {
    event.preventDefault();
    setTouched(true);
    if (creating || !version || !template) return;
    // A check still on its way does not hold the creation back: the backend checks the name again.
    if (!name.trim() || checked.error) {
      nameRef.current?.focus();
      return;
    }
    setCreating(true);
    setErrors({});
    createProject({ template, name, location, version })
      .then(async (project) => {
        toast({ title: t("newProject.created", { name: project.name }), tone: "success" });
        void navigate("/projects");
        onClose();
        if (openAfter) await openInEditor(project.id);
      })
      .catch((error: unknown) => {
        setCreating(false);
        setErrors(placeError(error, location));
      });
  };

  const nameError = errors.name ?? (touched || name ? checked.error : null) ?? undefined;
  const noEngine = versions !== null && versions.length === 0;
  const templateList = templates?.version === version ? templates.list : null;

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      title={t("newProject.title")}
      description={t("newProject.description")}
      size="md"
      dismissible={!creating}
      initialFocus={nameRef}
      footer={
        <>
          <Button variant="ghost" disabled={creating} onClick={onClose}>
            {t("ui.cancel")}
          </Button>
          <Button
            variant="primary"
            type="submit"
            form="new-project"
            loading={creating}
            disabled={!version || !template}
          >
            {t("newProject.create")}
          </Button>
        </>
      }
    >
      <form id="new-project" onSubmit={submit} className="flex flex-col gap-4" noValidate>
        {errors.form && <Banner tone="danger">{errors.form}</Banner>}

        <fieldset className="flex flex-col gap-1.5">
          <legend className="mb-1.5 text-xs font-medium text-muted">
            {t("newProject.template")}
          </legend>
          {templateList === null ? (
            <div
              aria-busy="true"
              aria-label={t("newProject.templatesLoading")}
              className="grid grid-cols-2 gap-2"
            >
              <Skeleton className="h-16 rounded-control" />
              <Skeleton className="h-16 rounded-control" />
            </div>
          ) : (
            <div className="grid grid-cols-2 gap-2">
              {templateList.map((item) => (
                <label
                  key={item.id}
                  className={cn(
                    "flex cursor-pointer flex-col gap-0.5 rounded-control border px-3 py-2.5 transition-colors duration-150",
                    "has-[:focus-visible]:ring-2 has-[:focus-visible]:ring-accent",
                    template === item.id
                      ? "border-accent bg-accent-soft"
                      : "border-border-strong bg-surface hover:bg-hover",
                  )}
                >
                  <input
                    type="radio"
                    name="template"
                    value={item.id}
                    checked={template === item.id}
                    onChange={() => {
                      setTemplate(item.id);
                    }}
                    className="sr-only"
                  />
                  <span className="text-sm font-medium text-text">{item.name}</span>
                  {item.description && (
                    <span className="text-xs text-muted">{item.description}</span>
                  )}
                </label>
              ))}
            </div>
          )}
        </fieldset>

        <Field
          label={t("newProject.name")}
          error={nameError}
          hint={checked.path ? t("newProject.path", { path: checked.path }) : undefined}
        >
          {(ids) => (
            <Input
              ref={nameRef}
              id={ids.id}
              aria-describedby={ids["aria-describedby"]}
              invalid={ids.invalid}
              value={name}
              placeholder={t("newProject.namePlaceholder")}
              autoComplete="off"
              spellCheck={false}
              onChange={(event) => {
                setName(event.target.value);
                setErrors((e) => without(e, "name"));
              }}
            />
          )}
        </Field>

        <Field label={t("newProject.location")} error={errors.location}>
          {(ids) => (
            <div className="flex gap-2">
              <Input
                id={ids.id}
                aria-describedby={ids["aria-describedby"]}
                invalid={ids.invalid}
                value={location}
                readOnly
                mono
                className="min-w-0 flex-1"
              />
              <Button onClick={chooseLocation}>{t("newProject.change")}</Button>
            </div>
          )}
        </Field>

        <Field label={t("newProject.engine")} error={errors.engine}>
          {(ids) =>
            noEngine ? (
              <div id={ids.id} className="flex flex-col gap-2">
                {latestJob && latestJob.phase !== "failed" ? (
                  <Progress
                    label={t("newProject.installLatest", { version: latest ?? "" })}
                    value={
                      latestJob.phase === "downloading" && latestJob.total > 0
                        ? (latestJob.received / latestJob.total) * 100
                        : null
                    }
                  />
                ) : (
                  <div className="flex items-center gap-3">
                    <p className="flex-1 text-sm text-muted">
                      {latest === null ? t("newProject.noVersion") : t("newProject.noEngine")}
                    </p>
                    {latest && (
                      <Button onClick={installLatest}>
                        {t("newProject.installLatest", { version: latest })}
                      </Button>
                    )}
                  </div>
                )}
              </div>
            ) : (
              <Select
                id={ids.id}
                aria-describedby={ids["aria-describedby"]}
                value={version}
                onValueChange={setVersion}
                disabled={versions === null}
                options={(versions ?? []).map((v) => ({ value: v, label: v }))}
              />
            )
          }
        </Field>

        <Checkbox
          checked={openAfter}
          onCheckedChange={setOpenAfter}
          label={t("newProject.openAfter")}
        />
      </form>
    </Dialog>
  );
}
