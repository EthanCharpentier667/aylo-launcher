import { mockIPC } from "@tauri-apps/api/mocks";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { App } from "@/app/App";
import { Providers } from "@/app/Providers";
import type { Settings } from "@/lib/settings";

const fresh: Settings = {
  version: 1,
  theme: "dark",
  projectsDir: "/home/me/AYLO Projects",
  enginesDir: null,
  channels: { preview: true, nightly: false },
  lastScreen: "projects",
  firstRunDone: false,
  defaultEngine: null,
  projectsView: "grid",
  projectsSort: "recent",
  installUpdatesOnQuit: true,
};

interface Backend {
  installed?: string[];
  offline?: boolean;
}

function backend({ installed = [], offline = false }: Backend = {}) {
  let settings = { ...fresh, defaultEngine: installed[0] ?? null };
  const calls = vi.fn();
  mockIPC(
    (command, args) => {
      calls(command, args);
      const a = args as Record<string, unknown>;
      switch (command) {
        case "ping":
          return { version: "0.1.0" };
        case "get_settings":
          return settings;
        case "update_settings":
          settings = { ...settings, ...(a.patch as Partial<Settings>) };
          return settings;
        case "running_installs":
        case "list_projects":
        case "running_processes":
          return [];
        case "list_installed":
          return installed.map((version) => ({ version, path: `/e/${version}`, sizeBytes: 1 }));
        case "get_catalog":
          if (offline) {
            // eslint-disable-next-line @typescript-eslint/only-throw-error
            throw { kind: "offline", message: "No connection." };
          }
          return {
            releases: [
              {
                version: "0.3.0",
                channel: "preview",
                tag: "v0.3.0",
                publishedAt: null,
                notesUrl: "",
                asset: { name: "a.zip", url: "", size: 52_428_800, checksumsUrl: "" },
                unavailable: null,
              },
            ],
            fetchedAt: 0,
            stale: false,
            problem: null,
            platform: null,
            hasStable: false,
          };
        case "install_engine":
          // Stays in progress: the download goes on in the background.
          return new Promise(() => undefined);
        case "list_templates":
          return [
            { id: "game", name: "Empty game", description: "" },
            { id: "star_catcher", name: "Star Catcher", description: "" },
          ];
        case "check_project_name":
          return `${String(a.location)}/${String(a.name)}`;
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
      <App />
    </Providers>,
  );
}

describe("WelcomePage", () => {
  it("leads a newcomer to a Star Catcher project in a few clicks", async () => {
    const calls = backend({ installed: ["0.2.0"] });
    const user = userEvent.setup();
    renderApp();

    expect(await screen.findByRole("heading", { name: "Welcome to AYLO" })).toBeInTheDocument();
    expect(screen.queryByRole("navigation")).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Get started" }));

    expect(await screen.findByText("AYLO 0.2.0 is installed and ready.")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Continue" }));

    await user.click(await screen.findByRole("button", { name: "Create a project" }));
    const dialog = await screen.findByRole("dialog", { name: "New project" });
    expect(await within(dialog).findByRole("radio", { name: /Star Catcher/ })).toBeChecked();
    expect(calls).toHaveBeenCalledWith("update_settings", { patch: { firstRunDone: true } });
  });

  it("installs the latest engine in one click and goes on while it downloads", async () => {
    const calls = backend();
    const user = userEvent.setup();
    renderApp();

    await user.click(await screen.findByRole("button", { name: "Get started" }));
    expect(
      await screen.findByText(/AYLO 0.3.0 \(52 MB\) is the latest version/),
    ).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Install 0.3.0" }));

    expect(calls).toHaveBeenCalledWith(
      "install_engine",
      expect.objectContaining({ version: "0.3.0" }),
    );
    expect(
      await screen.findByRole("heading", { name: "Make your first game" }),
    ).toBeInTheDocument();
    expect(screen.getByText("Starting the download of 0.3.0…")).toBeInTheDocument();
  });

  it("explains that an engine needs the internet, and still offers to add a game", async () => {
    backend({ offline: true });
    const user = userEvent.setup();
    renderApp();

    await user.click(await screen.findByRole("button", { name: "Get started" }));
    expect(await screen.findByText(/Installing an engine needs the internet/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Retry" })).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Continue" }));

    expect(await screen.findByRole("button", { name: "Add a folder" })).toBeInTheDocument();
  });

  it("can be skipped at any step, onto Projects, and shown again from Settings", async () => {
    const calls = backend();
    const user = userEvent.setup();
    renderApp();

    await user.click(await screen.findByRole("button", { name: "Get started" }));
    await user.click(screen.getByRole("button", { name: "Skip" }));

    expect(await screen.findByRole("heading", { level: 1, name: "Projects" })).toBeInTheDocument();
    expect(calls).toHaveBeenCalledWith("update_settings", { patch: { firstRunDone: true } });

    await user.click(screen.getByRole("link", { name: /Settings/ }));
    await user.click(await screen.findByRole("button", { name: "Show the welcome again" }));
    expect(await screen.findByRole("heading", { name: "Welcome to AYLO" })).toBeInTheDocument();
  });
});
