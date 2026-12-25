import { useCallback, useDeferredValue, useEffect, useRef, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { FolderPlus, LayoutGrid, List, Plus, Search } from "lucide-react";
import { Page } from "@/app/Page";
import { useNewProject } from "@/app/new-project-context";
import { useSettings } from "@/app/settings-context";
import { useShortcuts } from "@/app/useShortcuts";
import { Banner } from "@/components/ui/Banner";
import { Button } from "@/components/ui/Button";
import { EmptyState } from "@/components/ui/EmptyState";
import { IconButton } from "@/components/ui/IconButton";
import { Input } from "@/components/ui/Field";
import { Select } from "@/components/ui/Select";
import { Skeleton } from "@/components/ui/Skeleton";
import { useToast } from "@/components/ui/toast-context";
import { t } from "@/i18n";
import { cn } from "@/lib/cn";
import { pickFolder } from "@/lib/commands";
import { startInstall, useInstallJobs } from "@/lib/install-jobs";
import { openInEditor, playGame, revealInFolder, runGame, stopGame } from "@/lib/launch";
import {
  addProject,
  relocateProject,
  removeProject,
  setProjectPinned,
  type ProjectEntry,
} from "@/lib/projects";
import type { ProjectsSort, ProjectsView } from "@/lib/settings";
import { useCatalog } from "../installs/useInstallsData";
import { arrange } from "./arrange";
import { ChangeEngineDialog } from "./ChangeEngineDialog";
import { ProjectCard, type ProjectAction } from "./ProjectCard";
import { useProjects, useRunningProjects } from "./useProjects";

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function Skeletons({ layout }: { layout: ProjectsView }) {
  return (
    <ul
      aria-busy="true"
      aria-label={t("ui.loading")}
      className={
        layout === "grid"
          ? "grid grid-cols-[repeat(auto-fill,minmax(12rem,1fr))] gap-4"
          : "flex flex-col gap-2"
      }
    >
      {Array.from({ length: 6 }, (_, i) => (
        <li key={i}>
          <Skeleton
            className={
              layout === "grid" ? "aspect-[16/12] w-full rounded-card" : "h-16 w-full rounded-card"
            }
          />
        </li>
      ))}
    </ul>
  );
}

/** The home screen: find a project and open it (docs/design.md, Projects). */
export function ProjectsPage() {
  const { state: settingsState, update } = useSettings();
  const settings = settingsState.status === "ready" ? settingsState.settings : null;
  const view: ProjectsView = settings?.projectsView ?? "grid";
  const sort: ProjectsSort = settings?.projectsSort ?? "recent";

  const { state, reload } = useProjects();
  const running = useRunningProjects();
  const jobs = useInstallJobs();
  const catalog = useCatalog("");
  const { toast } = useToast();
  const { openNewProject } = useNewProject();
  const newProject = () => {
    openNewProject();
  };

  const [query, setQuery] = useState("");
  const deferredQuery = useDeferredValue(query);
  const [notice, setNotice] = useState<string | null>(null);
  const [changing, setChanging] = useState<ProjectEntry | null>(null);
  const [dragging, setDragging] = useState(false);
  const search = useRef<HTMLInputElement>(null);

  useShortcuts([
    {
      keys: "mod+f",
      run: () => {
        search.current?.focus();
        search.current?.select();
      },
    },
  ]);

  const fail = useCallback((error: unknown) => {
    setNotice(t("projects.actionError", { message: message(error) }));
  }, []);

  const add = useCallback(
    (path: string) => {
      setNotice(null);
      addProject(path).then((project) => {
        toast({ title: t("projects.added", { name: project.name }), tone: "success" });
      }, fail);
    },
    [fail, toast],
  );

  useEffect(() => {
    let stop: (() => void) | undefined;
    let active = true;
    try {
      void getCurrentWebview()
        .onDragDropEvent((event) => {
          const { type } = event.payload;
          if (type === "enter" || type === "over") setDragging(true);
          else setDragging(false);
          if (event.payload.type === "drop") event.payload.paths.forEach(add);
        })
        .then((unlisten) => {
          if (active) stop = unlisten;
          else unlisten();
        });
    } catch {
      // Outside Tauri (tests, the gallery) there is no window to drop on.
    }
    return () => {
      active = false;
      stop?.();
    };
  }, [add]);

  const releases = catalog.state.status === "ready" ? catalog.state.data.releases : [];
  const installable = new Set(releases.filter((r) => r.asset).map((r) => r.version));

  const onAction = useCallback(
    (action: ProjectAction, project: ProjectEntry) => {
      setNotice(null);
      switch (action) {
        case "open":
          openInEditor(project.id).then(() => {
            toast({ title: t("projects.opened", { name: project.name }) });
          }, fail);
          break;
        case "play":
          playGame(project.id).catch(fail);
          break;
        case "stop":
          stopGame(project.id).catch(fail);
          break;
        case "stopServer":
          stopGame(project.id, "server").catch(fail);
          break;
        case "runGame":
        case "runServer":
          runGame(project.id, action === "runServer").catch(fail);
          break;
        case "showInFolder":
          revealInFolder(project.path).catch(fail);
          break;
        case "changeEngine":
          setChanging(project);
          break;
        case "togglePin":
          setProjectPinned(project.id, !project.pinned).catch(fail);
          break;
        case "remove":
          removeProject(project.id).then(() => {
            toast({
              title: t("projects.removed", { name: project.name }),
              description: t("projects.removedDetail"),
            });
          }, fail);
          break;
        case "locate":
          pickFolder(t("projects.locateTitle", { name: project.name }))
            .then((path) => {
              if (path) return relocateProject(project.id, path);
              return undefined;
            })
            .catch(fail);
          break;
        case "installEngine":
          if (project.engine) startInstall(project.engine).catch(fail);
          break;
      }
    },
    [fail, toast],
  );

  const addFolder = () => {
    setNotice(null);
    pickFolder(t("projects.addTitle")).then((path) => {
      if (path) add(path);
    }, fail);
  };

  const projects = state.status === "ready" ? arrange(state.projects, deferredQuery, sort) : [];
  const hasProjects = state.status === "ready" && state.projects.length > 0;

  return (
    <Page
      title={t("page.projects.title")}
      actions={
        <>
          <Button icon={<FolderPlus />} onClick={addFolder}>
            {t("projects.add")}
          </Button>
          <Button variant="primary" icon={<Plus />} onClick={newProject}>
            {t("projects.new")}
          </Button>
        </>
      }
    >
      <div
        className={cn(
          "flex min-h-full flex-col gap-4 rounded-card pt-2 transition-colors duration-150",
          dragging && "outline-2 outline-offset-4 outline-accent outline-dashed",
        )}
      >
        {hasProjects && (
          <div className="flex items-center gap-2">
            <div className="relative min-w-0 flex-1">
              <Search
                aria-hidden
                className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-faint"
              />
              <Input
                ref={search}
                type="search"
                aria-label={t("projects.search")}
                placeholder={t("projects.searchPlaceholder")}
                value={query}
                onChange={(event) => {
                  setQuery(event.target.value);
                }}
                onKeyDown={(event) => {
                  if (event.key === "Escape") setQuery("");
                }}
                className="w-full pl-8"
              />
            </div>
            <Select
              aria-label={t("projects.sort")}
              value={sort}
              onValueChange={(value) => {
                void update({ projectsSort: value as ProjectsSort }).catch(fail);
              }}
              options={[
                { value: "recent", label: t("projects.sortRecent") },
                { value: "name", label: t("projects.sortName") },
              ]}
              className="w-44"
            />
            <IconButton
              label={view === "grid" ? t("projects.viewList") : t("projects.viewGrid")}
              icon={view === "grid" ? <List /> : <LayoutGrid />}
              onClick={() => {
                void update({ projectsView: view === "grid" ? "list" : "grid" }).catch(fail);
              }}
            />
          </div>
        )}
        {dragging && (
          <p className="sr-only" aria-live="polite">
            {t("projects.dropHint")}
          </p>
        )}
        {notice && (
          <Banner
            tone="danger"
            action={
              <Button
                size="sm"
                variant="ghost"
                onClick={() => {
                  setNotice(null);
                }}
              >
                {t("ui.dismiss")}
              </Button>
            }
          >
            {notice}
          </Banner>
        )}

        {state.status === "loading" && <Skeletons layout={view} />}
        {state.status === "error" && (
          <Banner
            tone="danger"
            action={
              <Button size="sm" onClick={reload}>
                {t("projects.retry")}
              </Button>
            }
          >
            {t("projects.loadError", { message: state.error.message })}
          </Banner>
        )}
        {state.status === "ready" && state.projects.length === 0 && (
          <EmptyState
            className="flex-1"
            icon={<FolderPlus />}
            title={t("projects.empty.title")}
            description={t("projects.empty.description")}
            actions={
              <>
                <Button variant="primary" size="lg" icon={<Plus />} onClick={newProject}>
                  {t("projects.create")}
                </Button>
                <Button size="lg" icon={<FolderPlus />} onClick={addFolder}>
                  {t("projects.add")}
                </Button>
              </>
            }
          />
        )}
        {hasProjects && projects.length === 0 && (
          <p className="text-sm text-muted">
            {t("projects.noMatch", { query: deferredQuery.trim() })}
          </p>
        )}
        {projects.length > 0 && (
          <ul
            aria-label={t("page.projects.title")}
            className={
              view === "grid"
                ? "grid grid-cols-[repeat(auto-fill,minmax(12rem,1fr))] gap-4"
                : "flex flex-col gap-2"
            }
          >
            {projects.map((project) => (
              <ProjectCard
                key={project.id}
                project={project}
                layout={view}
                editorRunning={running.get(project.id)?.has("editor") ?? false}
                gameRunning={running.get(project.id)?.has("game") ?? false}
                serverRunning={running.get(project.id)?.has("server") ?? false}
                installJob={project.engine ? jobs.get(project.engine) : undefined}
                installable={project.engine ? installable.has(project.engine) : false}
                onAction={onAction}
              />
            ))}
          </ul>
        )}
      </div>

      {changing && (
        <ChangeEngineDialog
          project={changing}
          onClose={() => {
            setChanging(null);
          }}
        />
      )}
    </Page>
  );
}
