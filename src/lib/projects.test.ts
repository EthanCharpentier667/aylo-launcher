import { mockIPC } from "@tauri-apps/api/mocks";
import { describe, expect, it, vi } from "vitest";
import { CommandError } from "./ipc";
import {
  addProject,
  checkProjectName,
  createProject,
  listProjects,
  relocateProject,
  setProjectPinned,
} from "./projects";

describe("projects", () => {
  it("lists the projects with their status", async () => {
    mockIPC((command) =>
      command === "list_projects"
        ? [
            {
              id: "a",
              path: "/games/a",
              name: "a",
              engine: null,
              addedAt: 1,
              lastOpenedAt: null,
              pinned: false,
              status: "missing_engine",
            },
          ]
        : null,
    );
    await expect(listProjects()).resolves.toMatchObject([{ id: "a", status: "missing_engine" }]);
  });

  it("sends the arguments each command expects", async () => {
    const seen = vi.fn();
    mockIPC((command, args) => {
      seen(command, args);
      return {};
    });
    await addProject("/games/a");
    await relocateProject("a", "/games/b");
    await setProjectPinned("a", true);
    const request = { template: "game", name: "My Game", location: "/games", version: "0.1.0" };
    await createProject(request);
    await checkProjectName("My Game", "/games");
    expect(seen).toHaveBeenCalledWith("add_project", { path: "/games/a" });
    expect(seen).toHaveBeenCalledWith("relocate_project", { id: "a", path: "/games/b" });
    expect(seen).toHaveBeenCalledWith("set_project_pinned", { id: "a", pinned: true });
    expect(seen).toHaveBeenCalledWith("create_project", { request });
    expect(seen).toHaveBeenCalledWith("check_project_name", {
      name: "My Game",
      location: "/games",
    });
  });

  it("rejects a folder that is not a game with its message", async () => {
    mockIPC(() => {
      // eslint-disable-next-line @typescript-eslint/only-throw-error
      throw { kind: "invalid_input", message: "/x is not an AYLO game: it has no project.luau." };
    });
    const error: unknown = await addProject("/x").catch((e: unknown) => e);
    expect(error).toBeInstanceOf(CommandError);
    expect(error).toMatchObject({ kind: "invalid_input" });
  });
});
