import { memo } from "react";
import {
  AlertTriangle,
  Cpu,
  FolderOpen,
  FolderSearch,
  MoreHorizontal,
  Pin,
  PinOff,
  Play,
  Server,
  Square,
  Trash2,
} from "lucide-react";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from "@/components/ui/ContextMenu";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/DropdownMenu";
import { IconButton } from "@/components/ui/IconButton";
import { ProjectCover } from "@/components/ui/ProjectCover";
import { t } from "@/i18n";
import { cn } from "@/lib/cn";
import { formatRelative } from "@/lib/format";
import type { InstallJob } from "@/lib/install-jobs";
import type { ProjectEntry } from "@/lib/projects";

export type ProjectAction =
  | "open"
  | "play"
  | "stop"
  | "runGame"
  | "runServer"
  | "stopServer"
  | "showInFolder"
  | "changeEngine"
  | "togglePin"
  | "remove"
  | "locate"
  | "installEngine";

export interface ProjectCardProps {
  project: ProjectEntry;
  layout: "grid" | "list";
  /** What runs, started by the launcher. */
  editorRunning: boolean;
  gameRunning: boolean;
  serverRunning: boolean;
  /** The install of the project's engine, when one runs. */
  installJob: InstallJob | undefined;
  /** Whether the project's engine version can be installed from the list. */
  installable: boolean;
  onAction: (action: ProjectAction, project: ProjectEntry) => void;
}

type Runs = Pick<ProjectCardProps, "editorRunning" | "gameRunning" | "serverRunning">;

function runningLabel({ editorRunning, gameRunning, serverRunning }: Runs) {
  if (gameRunning) return t("projects.running");
  if (serverRunning) return t("projects.runningServer");
  return editorRunning ? t("projects.runningEditor") : null;
}

function Status({ project, ...runs }: { project: ProjectEntry } & Runs) {
  const running = runningLabel(runs);
  if (project.status === "missing_folder") {
    return (
      <Badge tone="danger">
        <FolderSearch aria-hidden className="size-3" /> {t("projects.missingFolder")}
      </Badge>
    );
  }
  if (project.status === "missing_engine") {
    return (
      <Badge tone="warning">
        <AlertTriangle aria-hidden className="size-3" />{" "}
        {project.engine
          ? t("projects.missingEngine", { version: project.engine })
          : t("projects.noEngine")}
      </Badge>
    );
  }
  if (running) return <Badge tone="success">{running}</Badge>;
  return null;
}

function PrimaryAction({
  project,
  installJob,
  installable,
  onAction,
}: Omit<ProjectCardProps, "layout" | keyof Runs>) {
  if (project.status === "missing_folder") {
    return (
      <Button
        size="sm"
        onClick={() => {
          onAction("locate", project);
        }}
      >
        {t("projects.locate")}
      </Button>
    );
  }
  if (project.status === "missing_engine") {
    if (project.engine && (installable || installJob)) {
      const busy = installJob !== undefined && installJob.phase !== "failed";
      return (
        <Button
          size="sm"
          loading={busy}
          onClick={() => {
            onAction("installEngine", project);
          }}
        >
          {busy
            ? t("projects.installing", { version: project.engine })
            : t("projects.install", { version: project.engine })}
        </Button>
      );
    }
    return (
      <Button
        size="sm"
        onClick={() => {
          onAction("changeEngine", project);
        }}
      >
        {t("projects.chooseEngine")}
      </Button>
    );
  }
  return (
    <Button
      size="sm"
      aria-label={t("projects.openLabel", { name: project.name })}
      onClick={() => {
        onAction("open", project);
      }}
    >
      {t("projects.open")}
    </Button>
  );
}

/** Play, or Stop while the game or its server runs. Stop stays when the engine or the folder goes missing. */
function PlayButton({
  project,
  gameRunning,
  serverRunning,
  onAction,
}: Pick<ProjectCardProps, "project" | "gameRunning" | "serverRunning" | "onAction">) {
  const stops = gameRunning || serverRunning;
  if (!stops && project.status !== "ok") return null;
  return (
    <IconButton
      size="sm"
      label={t(stops ? "projects.stop" : "projects.play", { name: project.name })}
      icon={stops ? <Square /> : <Play />}
      onClick={() => {
        onAction(stops ? "stop" : "play", project);
      }}
    />
  );
}

/** The actions of ⋯, which a right-click on the card shows too: the items of the menu that holds them. */
function MenuItems({
  project,
  serverRunning,
  onAction,
  Item,
  Separator,
}: Pick<ProjectCardProps, "project" | "serverRunning" | "onAction"> & {
  Item: typeof DropdownMenuItem;
  Separator: typeof DropdownMenuSeparator;
}) {
  const ready = project.status === "ok";
  const item = (action: ProjectAction) => () => {
    onAction(action, project);
  };
  return (
    <>
      <Item icon={<Play />} disabled={!ready} onSelect={item("runGame")}>
        {t("projects.runGame")}
      </Item>
      {serverRunning ? (
        <Item icon={<Square />} onSelect={item("stopServer")}>
          {t("projects.stopServer")}
        </Item>
      ) : (
        <Item icon={<Server />} disabled={!ready} onSelect={item("runServer")}>
          {t("projects.runServer")}
        </Item>
      )}
      <Item
        icon={<FolderOpen />}
        disabled={project.status === "missing_folder"}
        onSelect={item("showInFolder")}
      >
        {t("projects.showInFolder")}
      </Item>
      <Item icon={<Cpu />} onSelect={item("changeEngine")}>
        {t("projects.changeEngine")}
      </Item>
      <Item icon={project.pinned ? <PinOff /> : <Pin />} onSelect={item("togglePin")}>
        {project.pinned ? t("projects.unpin") : t("projects.pin")}
      </Item>
      <Separator />
      <Item icon={<Trash2 />} tone="danger" onSelect={item("remove")}>
        {t("projects.remove")}
      </Item>
    </>
  );
}

function Menu(props: Pick<ProjectCardProps, "project" | "serverRunning" | "onAction">) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <IconButton
          size="sm"
          label={t("projects.more", { name: props.project.name })}
          icon={<MoreHorizontal />}
          noTooltip
        />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <MenuItems {...props} Item={DropdownMenuItem} Separator={DropdownMenuSeparator} />
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

/**
 * A project: its cover, name, engine version and last opened time, with Open (or what makes it openable), Play or Stop,
 * and the other actions in ⋯, or with a right-click on the card. A double-click on the card opens it too.
 */
export const ProjectCard = memo(function ProjectCard(props: ProjectCardProps) {
  const { project, layout, editorRunning, gameRunning, serverRunning, onAction } = props;
  const missingFolder = project.status === "missing_folder";
  const meta = (
    <p
      className={cn(
        "flex min-w-0 text-xs text-muted",
        layout === "grid" ? "flex-col gap-0.5" : "gap-2",
      )}
    >
      {project.engine && (
        <span className="truncate font-mono" title={project.engine}>
          {project.engine}
        </span>
      )}
      <span className="shrink-0">
        {project.lastOpenedAt
          ? t("projects.openedAt", { when: formatRelative(project.lastOpenedAt) })
          : t("projects.neverOpened")}
      </span>
    </p>
  );
  const open = () => {
    if (project.status === "ok") onAction("open", project);
  };

  const card = (
    // Double-click is a mouse shortcut for the Open button, which the keyboard reaches with Tab and Enter.
    // eslint-disable-next-line jsx-a11y/no-noninteractive-element-interactions
    <li
      aria-label={project.name}
      onDoubleClick={(event) => {
        if (!(event.target as HTMLElement).closest("button")) open();
      }}
      className={cn(
        "group rounded-card border border-border bg-surface [content-visibility:auto]",
        "transition-colors duration-150 ease-out focus-within:border-border-strong hover:border-border-strong",
        layout === "grid"
          ? "flex flex-col overflow-hidden [contain-intrinsic-size:auto_15rem]"
          : "flex items-center gap-4 p-2 pr-3 [contain-intrinsic-size:auto_4rem]",
      )}
    >
      <ProjectCover
        name={project.name}
        muted={missingFolder}
        className={
          layout === "grid" ? "aspect-[16/9]" : "size-12 shrink-0 rounded-control [&_span]:text-sm"
        }
      />
      <div
        className={cn(
          "flex min-w-0 flex-1 gap-3",
          layout === "grid" ? "flex-col p-3" : "items-center",
        )}
      >
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <div className="flex min-w-0 items-center gap-2">
            {project.pinned && (
              <Pin aria-label={t("projects.pin")} className="size-3.5 shrink-0 text-muted" />
            )}
            <h2 className="truncate text-sm font-semibold text-text" title={project.path}>
              {project.name}
            </h2>
          </div>
          {meta}
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <Status
            project={project}
            editorRunning={editorRunning}
            gameRunning={gameRunning}
            serverRunning={serverRunning}
          />
          <div className="ml-auto flex items-center gap-1">
            <PrimaryAction {...props} />
            <PlayButton
              project={project}
              gameRunning={gameRunning}
              serverRunning={serverRunning}
              onAction={onAction}
            />
            <Menu project={project} serverRunning={serverRunning} onAction={onAction} />
          </div>
        </div>
      </div>
    </li>
  );
  return (
    <ContextMenu>
      <ContextMenuTrigger asChild>{card}</ContextMenuTrigger>
      <ContextMenuContent>
        <MenuItems
          project={project}
          serverRunning={serverRunning}
          onAction={onAction}
          Item={ContextMenuItem}
          Separator={ContextMenuSeparator}
        />
      </ContextMenuContent>
    </ContextMenu>
  );
});
