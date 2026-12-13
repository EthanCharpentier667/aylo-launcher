import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { describe, expect, it, vi } from "vitest";
import { onSettingsChanged, updateSettings, type Settings } from "./settings";

const defaults: Settings = {
  version: 1,
  theme: "dark",
  projectsDir: null,
  enginesDir: null,
  channels: { preview: false, nightly: false },
  lastScreen: "projects",
  firstRunDone: false,
  defaultEngine: null,
  projectsView: "grid",
  projectsSort: "recent",
  installUpdatesOnQuit: true,
};

describe("settings", () => {
  it("sends the patch as `patch`", async () => {
    const seen = vi.fn();
    mockIPC((command, args) => {
      seen(command, args);
      return { ...defaults, theme: "light" };
    });

    await expect(updateSettings({ theme: "light" })).resolves.toMatchObject({ theme: "light" });
    expect(seen).toHaveBeenCalledWith("update_settings", { patch: { theme: "light" } });
  });

  it("passes an invalid folder error through", async () => {
    mockIPC(() => {
      // Tauri rejects with the serialised AppError, a plain object.
      // eslint-disable-next-line @typescript-eslint/only-throw-error
      throw { kind: "invalid_input", message: "relative is not a full path." };
    });

    await expect(updateSettings({ projectsDir: "relative" })).rejects.toMatchObject({
      kind: "invalid_input",
    });
  });

  it("listens to settings-changed", async () => {
    mockIPC(() => undefined, { shouldMockEvents: true });
    const handler = vi.fn();

    const unlisten = await onSettingsChanged(handler);
    await emit("settings-changed", { ...defaults, lastScreen: "learn" });
    unlisten();

    expect(handler).toHaveBeenCalledWith(expect.objectContaining({ lastScreen: "learn" }));
  });
});
