import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { MemoryRouter } from "react-router";
import { NewProjectProvider } from "@/app/NewProjectProvider";
import { Providers } from "@/app/Providers";
import type { ProjectEntry } from "@/lib/projects";
import type { Settings } from "@/lib/settings";
import { FailedStarts } from "./FailedStarts";
import { ProjectsPage } from "./ProjectsPage";

const settings: Settings = {
  version: 1,
  theme: "dark",
  projectsDir: null,
  enginesDir: null,
  channels: { preview: true, nightly: false },
  lastScreen: "projects",
  firstRunDone: true,
  defaultEngine: "0.1.0",
  projectsView: "grid",
  projectsSort: "recent",
  installUpdatesOnQuit: true,
};

function project(name: string, extra: Partial<ProjectEntry> = {}): ProjectEntry {
  return {
    id: name.toLowerCase().replace(/ /g, "-"),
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

function backend(projects: ProjectEntry[] | "error") {
  const calls = vi.fn();
  mockIPC(
    (command, args) => {
      calls(command, args);
      switch (command) {
        case "get_settings":
          return settings;
        case "running_installs":
        case "running_processes":
          return [];
        case "list_projects":
          if (projects === "error") {
            // eslint-disable-next-line @typescript-eslint/only-throw-error
            throw { kind: "io", message: "Permission denied." };
          }
          return projects;
        case "get_catalog":
          return {
            releases: [],
            fetchedAt: 0,
            stale: false,
            problem: null,
            platform: null,
            hasStable: false,
          };
        case "list_installed":
          return ["0.2.0", "0.1.0"].map((version) => ({ version }));
        case "is_older_engine":
          return (args as { version: string }).version === "0.1.0";
        case "open_in_editor":
          return { pid: 1, projectId: "a", kind: "editor", version: "0.1.0", log: "/l" };
        default:
          return null;
      }
    },
    { shouldMockEvents: true },
  );
  return calls;
}

function renderPage() {
  render(
    <Providers>
      <MemoryRouter>
        <NewProjectProvider>
          <ProjectsPage />
          <FailedStarts />
        </NewProjectProvider>
      </MemoryRouter>
    </Providers>,
  );
}

describe("ProjectsPage", () => {
  it("invites to add a folder when the list is empty", async () => {
    const calls = backend([]);
    const user = userEvent.setup();
    renderPage();

    expect(await screen.findByText("No projects yet")).toBeInTheDocument();
    const [add] = screen.getAllByRole("button", { name: "Add folder" });
    if (!add) throw new Error("no Add folder button");
    await user.click(add);
    await waitFor(() => {
      expect(calls).toHaveBeenCalledWith("pick_folder", {
        title: "Choose the folder of an AYLO game",
        start: null,
      });
    });
  });

  it("shows each project with the action its state allows", async () => {
    backend([
      project("Space Game"),
      project("Old Game", { status: "missing_engine", engine: "0.0.9" }),
      project("Lost Game", { status: "missing_folder" }),
      project("Fresh Game", { status: "missing_engine", engine: null }),
    ]);
    renderPage();

    const space = await screen.findByRole("listitem", { name: "Space Game" });
    expect(
      within(space).getByRole("button", { name: "Open Space Game in the editor" }),
    ).toBeInTheDocument();
    const old = screen.getByRole("listitem", { name: "Old Game" });
    expect(within(old).getByText("0.0.9 not installed")).toBeInTheDocument();
    expect(within(old).getByRole("button", { name: "Choose a version" })).toBeInTheDocument();
    const lost = screen.getByRole("listitem", { name: "Lost Game" });
    expect(within(lost).getByRole("button", { name: "Locate…" })).toBeInTheDocument();
    const fresh = screen.getByRole("listitem", { name: "Fresh Game" });
    expect(within(fresh).getByText("No engine version")).toBeInTheDocument();
  });

  it("opens a project and says so", async () => {
    const calls = backend([project("Space Game")]);
    const user = userEvent.setup();
    renderPage();

    await user.click(await screen.findByRole("button", { name: "Open Space Game in the editor" }));

    await waitFor(() => {
      expect(calls).toHaveBeenCalledWith("open_in_editor", { projectId: "space-game" });
    });
    expect(await screen.findByText("Opening Space Game…")).toBeInTheDocument();
  });

  it("filters as you type, and says when nothing matches", async () => {
    backend([project("Space Game"), project("Kart Racer")]);
    const user = userEvent.setup();
    renderPage();

    const search = await screen.findByRole("searchbox", { name: "Search projects" });
    await user.type(search, "kart");
    await waitFor(() => {
      expect(screen.queryByRole("listitem", { name: "Space Game" })).not.toBeInTheDocument();
    });
    expect(screen.getByRole("listitem", { name: "Kart Racer" })).toBeInTheDocument();
    await user.clear(search);
    await user.type(search, "zzz");
    expect(await screen.findByText("No project matches “zzz”.")).toBeInTheDocument();
  });

  it("removes a project from the list and says its files stay", async () => {
    const calls = backend([project("Space Game")]);
    const user = userEvent.setup();
    renderPage();

    await user.click(await screen.findByRole("button", { name: "More actions for Space Game" }));
    await user.click(await screen.findByRole("menuitem", { name: "Remove from list" }));

    await waitFor(() => {
      expect(calls).toHaveBeenCalledWith("remove_project", { id: "space-game" });
    });
    expect(await screen.findByText("Its files stay where they are.")).toBeInTheDocument();
  });

  it("plays a game, then stops it", async () => {
    const calls = backend([project("Space Game")]);
    const user = userEvent.setup();
    renderPage();

    await user.click(await screen.findByRole("button", { name: "Play Space Game" }));
    expect(calls).toHaveBeenCalledWith("play_game", { projectId: "space-game" });

    const run = (pid: number, kind: string) => ({
      pid,
      projectId: "space-game",
      kind,
      version: "0.1.0",
      log: "/l",
    });
    await act(async () => {
      await emit("running-changed", [run(1, "server"), run(2, "game")]);
    });
    expect(screen.getByText("Running")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Stop Space Game" }));
    expect(calls).toHaveBeenCalledWith("stop_game", { projectId: "space-game", kind: null });

    await act(async () => {
      await emit("running-changed", []);
    });
    expect(screen.getByRole("button", { name: "Play Space Game" })).toBeInTheDocument();
  });

  it("stops a server alone from the menu, and offers no stop for the editor", async () => {
    const calls = backend([project("Space Game")]);
    const user = userEvent.setup();
    renderPage();
    await screen.findByRole("listitem", { name: "Space Game" });
    const run = { pid: 1, projectId: "space-game", version: "0.1.0", log: "/l" };

    await act(async () => {
      await emit("running-changed", [{ ...run, kind: "editor" }]);
    });
    expect(screen.getByText("Editor open")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Stop Space Game" })).not.toBeInTheDocument();

    await act(async () => {
      await emit("running-changed", [{ ...run, kind: "server" }]);
    });
    expect(screen.getByText("Server running")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "More actions for Space Game" }));
    await user.click(await screen.findByRole("menuitem", { name: "Stop the server" }));
    expect(calls).toHaveBeenCalledWith("stop_game", { projectId: "space-game", kind: "server" });
  });

  it("shows the same actions with a right-click on the card as in its menu", async () => {
    const calls = backend([project("Space Game"), project("Old", { status: "missing_folder" })]);
    const user = userEvent.setup();
    renderPage();
    const names = () => screen.getAllByRole("menuitem").map((item) => item.textContent);

    await user.click(await screen.findByRole("button", { name: "More actions for Space Game" }));
    await screen.findByRole("menu");
    const fromButton = names();
    await user.keyboard("{Escape}");
    await waitFor(() => {
      expect(screen.queryByRole("menu")).not.toBeInTheDocument();
    });

    const rightClick = async (target: Element) => {
      await user.pointer({ keys: "[MouseRight]", target });
      await screen.findByRole("menu");
    };
    await rightClick(screen.getByRole("heading", { name: "Space Game" }));
    expect(names()).toEqual(fromButton);
    await user.click(screen.getByRole("menuitem", { name: "Show in folder" }));
    expect(calls).toHaveBeenCalledWith("reveal_in_folder", { path: "/games/Space Game" });
    // Nothing of the right-click reaches the card: the editor stays closed.
    expect(calls).not.toHaveBeenCalledWith("open_in_editor", expect.anything());

    await rightClick(screen.getByRole("heading", { name: "Old" }));
    expect(screen.getByRole("menuitem", { name: "Show in folder" })).toHaveAttribute(
      "data-disabled",
    );
  });

  it("warns before a project goes back to an older engine", async () => {
    const calls = backend([project("Space Game", { engine: "0.2.0", lastOpenedAt: 5 })]);
    const user = userEvent.setup();
    renderPage();
    await user.click(await screen.findByRole("button", { name: "More actions for Space Game" }));
    await user.click(await screen.findByRole("menuitem", { name: "Change engine version" }));

    const version = await screen.findByRole("combobox", { name: "Engine version" });
    await waitFor(() => {
      expect(version).toHaveTextContent("0.2.0");
    });
    expect(screen.queryByText(/which is newer/)).not.toBeInTheDocument();
    version.focus();
    await user.keyboard("{Enter}");
    await user.click(await screen.findByRole("option", { name: "0.1.0" }));

    expect(
      await screen.findByText(/last opened this project with 0\.2\.0, which is newer/),
    ).toBeInTheDocument();
    expect(calls).toHaveBeenCalledWith("is_older_engine", { version: "0.1.0", than: "0.2.0" });
    await user.click(screen.getByRole("button", { name: "Use this version" }));
    expect(calls).toHaveBeenCalledWith("set_project_engine", {
      id: "space-game",
      version: "0.1.0",
    });
  });

  it("shows why the list could not be read", async () => {
    backend("error");
    renderPage();

    expect(await screen.findByText(/Permission denied/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Retry" })).toBeInTheDocument();
  });

  it("shows the end of the log when a start fails", async () => {
    backend([project("Space Game")]);
    renderPage();
    await screen.findByRole("listitem", { name: "Space Game" });

    await act(async () => {
      await emit("run-ended", {
        pid: 1,
        projectId: "space-game",
        kind: "editor",
        code: 3,
        failedStart: true,
        log: "/logs/space-game-editor-1.log",
        logTail: "cannot open display",
      });
    });

    const dialog = await screen.findByRole("dialog", { name: "Space Game could not start" });
    expect(within(dialog).getByText("cannot open display")).toBeInTheDocument();
    expect(within(dialog).getByText(/with code 3/)).toBeInTheDocument();
  });
});
