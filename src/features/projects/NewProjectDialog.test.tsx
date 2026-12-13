import { mockIPC } from "@tauri-apps/api/mocks";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { describe, expect, it, vi } from "vitest";
import { NewProjectProvider } from "@/app/NewProjectProvider";
import { Providers } from "@/app/Providers";
import { isMac } from "@/app/shortcuts";
import type { Settings } from "@/lib/settings";

const settings: Settings = {
  version: 1,
  theme: "dark",
  projectsDir: "/home/me/AYLO Projects",
  enginesDir: null,
  channels: { preview: true, nightly: false },
  lastScreen: "projects",
  firstRunDone: true,
  defaultEngine: "0.2.0",
  projectsView: "grid",
  projectsSort: "recent",
  installUpdatesOnQuit: true,
};

function backend({ installed = ["0.1.0", "0.2.0"] }: { installed?: string[] } = {}) {
  const calls = vi.fn();
  mockIPC(
    (command, args) => {
      calls(command, args);
      const a = args as Record<string, unknown>;
      switch (command) {
        case "get_settings":
          return settings;
        case "running_installs":
          return [];
        case "list_installed":
          return installed.map((version) => ({ version, path: `/e/${version}`, sizeBytes: 1 }));
        case "get_catalog":
          return {
            releases: [
              { version: "0.3.0", channel: "preview", asset: { size: 1 }, unavailable: null },
            ],
            fetchedAt: 0,
            stale: false,
            problem: null,
          };
        case "list_templates":
          return [
            { id: "game", name: "Empty game", description: "A game with nothing in it yet." },
            { id: "star_catcher", name: "Star Catcher", description: "The Quickstart game." },
          ];
        case "check_project_name": {
          const name = String(a.name).trim();
          if (!name) {
            // eslint-disable-next-line @typescript-eslint/only-throw-error
            throw { kind: "invalid_input", message: "Give the project a name." };
          }
          if (name === "Taken") {
            // eslint-disable-next-line @typescript-eslint/only-throw-error
            throw { kind: "conflict", message: "A folder named Taken already exists." };
          }
          return `${String(a.location)}/${name}`;
        }
        case "create_project":
          return { id: "p1", name: (a.request as { name: string }).name, path: "/x" };
        case "open_in_editor":
          return { pid: 1, projectId: "p1", kind: "editor" };
        default:
          return null;
      }
    },
    { shouldMockEvents: true },
  );
  return calls;
}

function renderApp() {
  render(
    <Providers>
      <MemoryRouter>
        <NewProjectProvider>
          <p>Home</p>
        </NewProjectProvider>
      </MemoryRouter>
    </Providers>,
  );
}

// Enter and Create submit the form through the footer's button (form="new-project"), which jsdom does not follow:
// submit the form itself.
function submit(dialog: HTMLElement) {
  const form = dialog.querySelector("form");
  if (!form) throw new Error("The dialog has no form.");
  fireEvent.submit(form);
}

const newProjectKeys = isMac ? "{Meta>}n{/Meta}" : "{Control>}n{/Control}";

describe("NewProjectDialog", () => {
  it("creates a project and opens it in three steps: Cmd+N, a name, Enter", async () => {
    const calls = backend();
    const user = userEvent.setup();
    renderApp();
    await screen.findByText("Home");

    await user.keyboard(newProjectKeys);
    const dialog = await screen.findByRole("dialog", { name: "New project" });
    expect(await within(dialog).findByRole("radio", { name: /Empty game/ })).toBeChecked();
    await waitFor(() => {
      expect(within(dialog).getByRole("textbox", { name: "Name" })).toHaveFocus();
    });
    await user.keyboard("Space Game");
    expect(
      await within(dialog).findByText("Creates /home/me/AYLO Projects/Space Game"),
    ).toBeInTheDocument();
    submit(dialog);

    await waitFor(() => {
      expect(calls).toHaveBeenCalledWith("create_project", {
        request: {
          template: "game",
          name: "Space Game",
          location: "/home/me/AYLO Projects",
          version: "0.2.0",
        },
      });
    });
    await waitFor(() => {
      expect(calls).toHaveBeenCalledWith("open_in_editor", { projectId: "p1" });
    });
    expect(await screen.findByText("Space Game created")).toBeInTheDocument();
    expect(screen.queryByRole("dialog", { name: "New project" })).not.toBeInTheDocument();
  });

  it("shows a bad name next to its field and creates nothing", async () => {
    const calls = backend();
    const user = userEvent.setup();
    renderApp();
    await screen.findByText("Home");
    await user.keyboard(newProjectKeys);
    const dialog = await screen.findByRole("dialog", { name: "New project" });
    await within(dialog).findByRole("radio", { name: /Empty game/ });

    await user.type(within(dialog).getByRole("textbox", { name: "Name" }), "Taken");
    expect(
      await within(dialog).findByText("A folder named Taken already exists."),
    ).toBeInTheDocument();
    submit(dialog);
    expect(calls).not.toHaveBeenCalledWith("create_project", expect.anything());
  });

  it("offers to install the latest engine when none is installed", async () => {
    backend({ installed: [] });
    const user = userEvent.setup();
    renderApp();
    await screen.findByText("Home");
    await user.keyboard(newProjectKeys);

    const dialog = await screen.findByRole("dialog", { name: "New project" });
    expect(
      await within(dialog).findByRole("button", { name: "Install 0.3.0" }),
    ).toBeInTheDocument();
    expect(within(dialog).getByRole("button", { name: "Create" })).toBeDisabled();
  });

  it("closes with Esc without creating anything", async () => {
    const calls = backend();
    const user = userEvent.setup();
    renderApp();
    await screen.findByText("Home");
    await user.keyboard(newProjectKeys);
    await screen.findByRole("dialog", { name: "New project" });

    await user.keyboard("{Escape}");
    await waitFor(() => {
      expect(screen.queryByRole("dialog", { name: "New project" })).not.toBeInTheDocument();
    });
    expect(calls).not.toHaveBeenCalledWith("create_project", expect.anything());
  });
});
