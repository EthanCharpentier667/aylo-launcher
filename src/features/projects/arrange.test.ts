import { describe, expect, it } from "vitest";
import type { ProjectEntry } from "@/lib/projects";
import { arrange } from "./arrange";

function project(name: string, extra: Partial<ProjectEntry> = {}): ProjectEntry {
  return {
    id: name,
    path: `/games/${name}`,
    name,
    engine: "0.1.0",
    addedAt: 1,
    lastOpenedAt: null,
    pinned: false,
    status: "ok",
    ...extra,
  };
}

describe("arrange", () => {
  const list = [
    project("Zebra", { lastOpenedAt: 30 }),
    project("apple", { lastOpenedAt: 10 }),
    project("Mango", { addedAt: 20, path: "/work/fruit/Mango" }),
    project("Pinned", { pinned: true }),
  ];

  it("puts pinned projects first, then the most recent", () => {
    expect(arrange(list, "", "recent").map((p) => p.name)).toEqual([
      "Pinned",
      "Zebra",
      "Mango",
      "apple",
    ]);
  });

  it("sorts by name ignoring case", () => {
    expect(arrange(list, "", "name").map((p) => p.name)).toEqual([
      "Pinned",
      "apple",
      "Mango",
      "Zebra",
    ]);
  });

  it("searches names and folders", () => {
    expect(arrange(list, "  APP ", "name").map((p) => p.name)).toEqual(["apple"]);
    expect(arrange(list, "fruit", "name").map((p) => p.name)).toEqual(["Mango"]);
    expect(arrange(list, "nothing", "name")).toEqual([]);
  });
});
