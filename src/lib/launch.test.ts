import { mockIPC } from "@tauri-apps/api/mocks";
import { describe, expect, it, vi } from "vitest";
import { openInEditor, playGame, revealInFolder, runGame, stopGame } from "./launch";

describe("launch", () => {
  it("sends the project and the kind of run", async () => {
    const seen = vi.fn();
    mockIPC((command, args) => {
      seen(command, args);
      return command === "reveal_in_folder" || command === "stop_game"
        ? null
        : { pid: 1, projectId: "a", kind: "editor" };
    });

    await expect(openInEditor("a")).resolves.toMatchObject({ pid: 1 });
    await runGame("a");
    await runGame("a", true);
    await playGame("a");
    await stopGame("a");
    await stopGame("a", "server");
    await revealInFolder("/games/a");

    expect(seen.mock.calls).toEqual([
      ["open_in_editor", { projectId: "a" }],
      ["run_game", { projectId: "a", server: false }],
      ["run_game", { projectId: "a", server: true }],
      ["play_game", { projectId: "a" }],
      ["stop_game", { projectId: "a", kind: null }],
      ["stop_game", { projectId: "a", kind: "server" }],
      ["reveal_in_folder", { path: "/games/a" }],
    ]);
  });

  it("rejects with the reason a start failed", async () => {
    mockIPC(() => {
      // eslint-disable-next-line @typescript-eslint/only-throw-error
      throw {
        kind: "not_found",
        message: "Engine 0.1.0 is not installed. Install it from Installs.",
      };
    });
    await expect(openInEditor("a")).rejects.toMatchObject({ kind: "not_found" });
  });
});
