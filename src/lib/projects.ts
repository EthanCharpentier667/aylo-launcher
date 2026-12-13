import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { call } from "./ipc";

/** Mirrors `src-tauri/src/projects`. Times are milliseconds since the Unix epoch. */
export interface Project {
  id: string;
  path: string;
  /** The folder name. */
  name: string;
  /** The engine version it opens with; `null` until one is chosen. */
  engine: string | null;
  addedAt: number;
  lastOpenedAt: number | null;
  pinned: boolean;
}

/** `missing_folder`: the folder or its `project.luau` is gone. `missing_engine`: its version is not installed. */
export type ProjectStatus = "ok" | "missing_folder" | "missing_engine";

export interface ProjectEntry extends Project {
  status: ProjectStatus;
}

export const PROJECTS_CHANGED = "projects-changed";

/** The projects, pinned first, then the most recently opened first. */
export function listProjects(): Promise<ProjectEntry[]> {
  return call<ProjectEntry[]>("list_projects");
}

/** Adds a game folder (one with a `project.luau`) with the default engine; adding it twice returns the first. */
export function addProject(path: string): Promise<Project> {
  return call<Project>("add_project", { path });
}

/** Forgets a project. Its files stay where they are. */
export function removeProject(id: string): Promise<void> {
  return call<undefined>("remove_project", { id });
}

export function relocateProject(id: string, path: string): Promise<Project> {
  return call<Project>("relocate_project", { id, path });
}

export function setProjectEngine(id: string, version: string): Promise<Project> {
  return call<Project>("set_project_engine", { id, version });
}

/** Records that a project was just opened. */
export function touchProject(id: string): Promise<Project> {
  return call<Project>("touch_project", { id });
}

export function setProjectPinned(id: string, pinned: boolean): Promise<Project> {
  return call<Project>("set_project_pinned", { id, pinned });
}

/** A template of an installed engine version. `description` is empty for one the launcher does not know. */
export interface TemplateInfo {
  id: string;
  name: string;
  description: string;
}

export interface NewProject {
  /** The template's folder name, from `listTemplates`. */
  template: string;
  name: string;
  /** The folder the project goes in. */
  location: string;
  /** An installed engine version. */
  version: string;
}

/** The templates of an installed version, the known ones first. */
export function listTemplates(version: string): Promise<TemplateInfo[]> {
  return call<TemplateInfo[]>("list_templates", { version });
}

/** Copies a template to a new folder and adds it to the list with that version. A failure leaves nothing. */
export function createProject(request: NewProject): Promise<Project> {
  return call<Project>("create_project", { request });
}

/**
 * Checks a project name as the user types it: resolves with the full path the project would have, rejects with
 * `invalid_input` (a bad name) or `conflict` (the folder exists).
 */
export function checkProjectName(name: string, location: string): Promise<string> {
  return call<string>("check_project_name", { name, location });
}

/** Calls `handler` after the list of projects changes. */
export function onProjectsChanged(handler: () => void): Promise<UnlistenFn> {
  return listen(PROJECTS_CHANGED, () => {
    handler();
  });
}
