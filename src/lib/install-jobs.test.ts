import { act, renderHook } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { CommandError } from "./ipc";
import type { InstallEvent, InstalledEngine } from "./install";

const installEngine =
  vi.fn<(version: string, onEvent: (event: InstallEvent) => void) => Promise<InstalledEngine>>();
vi.mock("./install", () => ({
  installEngine: (version: string, onEvent: (event: InstallEvent) => void) =>
    installEngine(version, onEvent),
  cancelInstall: vi.fn(() => Promise.resolve()),
}));

const { dismissInstall, startInstall, useInstallJobs } = await import("./install-jobs");

const engine = { version: "0.1.0" } as InstalledEngine;

describe("install jobs", () => {
  beforeEach(() => {
    installEngine.mockReset();
  });

  it("follows the progress, then forgets a finished install", async () => {
    let send: (event: InstallEvent) => void = () => undefined;
    let finish: (engine: InstalledEngine) => void = () => undefined;
    installEngine.mockImplementation((_, onEvent) => {
      send = onEvent;
      return new Promise((resolve) => {
        finish = resolve;
      });
    });
    const { result } = renderHook(() => useInstallJobs());

    let done: Promise<InstalledEngine | null> = Promise.resolve(null);
    act(() => {
      done = startInstall("0.1.0");
    });
    expect(result.current.get("0.1.0")).toEqual({ phase: "starting" });
    act(() => {
      send({ event: "downloading", data: { received: 10, total: 100, bytesPerSecond: 5 } });
    });
    expect(result.current.get("0.1.0")).toEqual({
      phase: "downloading",
      received: 10,
      total: 100,
      bytesPerSecond: 5,
    });
    await act(async () => {
      finish(engine);
      await done;
    });
    expect(result.current.has("0.1.0")).toBe(false);
  });

  it("keeps a failure until it is dismissed, and forgets a cancel", async () => {
    installEngine.mockRejectedValueOnce(new CommandError({ kind: "no_space", message: "Full." }));
    const { result } = renderHook(() => useInstallJobs());

    await act(async () => {
      await expect(startInstall("0.2.0")).rejects.toThrow("Full.");
    });
    expect(result.current.get("0.2.0")).toEqual({
      phase: "failed",
      error: { kind: "no_space", message: "Full." },
    });
    act(() => {
      dismissInstall("0.2.0");
    });
    expect(result.current.has("0.2.0")).toBe(false);

    installEngine.mockRejectedValueOnce(
      new CommandError({ kind: "cancelled", message: "Cancelled." }),
    );
    await act(async () => {
      await expect(startInstall("0.2.0")).resolves.toBeNull();
    });
    expect(result.current.has("0.2.0")).toBe(false);
  });
});
