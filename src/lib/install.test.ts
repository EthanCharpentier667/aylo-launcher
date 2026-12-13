import { mockIPC } from "@tauri-apps/api/mocks";
import { describe, expect, it, vi } from "vitest";
import { cancelInstall, installEngine, setDefaultEngine, type InstallEvent } from "./install";

describe("install", () => {
  it("passes the version and a channel, and resolves with the engine", async () => {
    const seen = vi.fn();
    mockIPC((command, args) => {
      seen(command, args);
      return { version: "0.1.0", path: "/e/0.1.0", sizeBytes: 1, platform: "macos", arch: "arm64" };
    });
    const events: InstallEvent[] = [];

    await expect(installEngine("0.1.0", (e) => events.push(e))).resolves.toMatchObject({
      version: "0.1.0",
    });
    const [command, args] = seen.mock.calls[0] as [string, Record<string, unknown>];
    expect(command).toBe("install_engine");
    expect(args.version).toBe("0.1.0");
    expect(args.onEvent).toBeDefined();
  });

  it("rejects with the install's error", async () => {
    mockIPC(() => {
      // Tauri rejects with the serialised AppError, a plain object.
      // eslint-disable-next-line @typescript-eslint/only-throw-error
      throw { kind: "no_space", message: "Installing 0.1.0 needs about 300 MB free." };
    });
    await expect(installEngine("0.1.0", () => undefined)).rejects.toMatchObject({
      kind: "no_space",
    });
  });

  it("sends the version to cancel and to set as default", async () => {
    const seen = vi.fn();
    mockIPC((command, args) => {
      seen(command, args);
      return null;
    });
    await cancelInstall("0.1.0");
    await setDefaultEngine(null);
    expect(seen).toHaveBeenCalledWith("cancel_install", { version: "0.1.0" });
    expect(seen).toHaveBeenCalledWith("set_default_engine", { version: null });
  });
});
