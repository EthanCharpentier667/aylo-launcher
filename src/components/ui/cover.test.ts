import { describe, expect, it } from "vitest";
import { coverFor, hashName, initialsOf } from "./cover";

describe("initialsOf", () => {
  it.each([
    ["Star Catcher", "SC"],
    ["my_game", "MG"],
    ["space-miner", "SM"],
    ["NeonDrift", "ND"],
    ["pong", "PO"],
    ["  Kart   Racer  ", "KR"],
    ["élan vital", "ÉV"],
    ["42 Lives", "4L"],
    ["!!!", "?"],
    ["", "?"],
  ])("%j gives %j", (name, initials) => {
    expect(initialsOf(name)).toBe(initials);
  });
});

describe("coverFor", () => {
  it("is deterministic", () => {
    expect(coverFor("Star Catcher")).toEqual(coverFor("Star Catcher"));
    expect(hashName("Pong")).toBe(hashName("Pong"));
  });

  it("ignores case, so a renamed folder keeps its cover", () => {
    expect(coverFor("star catcher").from).toBe(coverFor("Star Catcher").from);
  });

  it("gives different names different colours", () => {
    const names = ["Pong", "Orbit", "Neon Drift", "Kart Racer", "Star Catcher", "space-miner"];
    const hues = new Set(names.map((name) => coverFor(name).from));
    expect(hues.size).toBe(names.length);
  });

  it("stays in the lightness range that keeps white initials readable", () => {
    for (const name of ["a", "b", "Pong", "Orbit", "zzz", "Star Catcher"]) {
      const { from, to, angle } = coverFor(name);
      expect(from).toMatch(/^oklch\(0\.52 0\.15 \d+\)$/);
      expect(to).toMatch(/^oklch\(0\.42 0\.13 \d+\)$/);
      expect(angle).toBeGreaterThanOrEqual(115);
      expect(angle).toBeLessThanOrEqual(190);
    }
  });
});
