import type { ProjectEntry } from "@/lib/projects";
import type { ProjectsSort } from "@/lib/settings";

/** The projects matching `query` (name or folder, any case), pinned first, then in the chosen order. */
export function arrange(
  projects: ProjectEntry[],
  query: string,
  sort: ProjectsSort,
): ProjectEntry[] {
  const q = query.trim().toLowerCase();
  const matching = q
    ? projects.filter((p) => p.name.toLowerCase().includes(q) || p.path.toLowerCase().includes(q))
    : projects;
  const byName = (a: ProjectEntry, b: ProjectEntry) =>
    a.name.localeCompare(b.name, undefined, { sensitivity: "base", numeric: true });
  const byRecent = (a: ProjectEntry, b: ProjectEntry) =>
    (b.lastOpenedAt ?? b.addedAt) - (a.lastOpenedAt ?? a.addedAt);
  return [...matching].sort(
    (a, b) => Number(b.pinned) - Number(a.pinned) || (sort === "name" ? byName : byRecent)(a, b),
  );
}
