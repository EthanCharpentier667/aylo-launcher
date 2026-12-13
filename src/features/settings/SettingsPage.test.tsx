import { mockIPC } from "@tauri-apps/api/mocks";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "@/app/App";
import { Providers } from "@/app/Providers";
import type { Settings } from "@/lib/settings";

const base: Settings = {
  version: 1,
  theme: "dark",
  projectsDir: null,
  enginesDir: null,
  channels: { preview: true, nightly: false },
  lastScreen: "settings",
  firstRunDone: true,
  defaultEngine: "0.2.0",
  projectsView: "grid",
  projectsSort: "recent",
  installUpdatesOnQuit: true,
};

function backend(installed: string[] = ["0.2.0", "0.1.0"]) {
  let settings = { ...base };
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
        case "reset_launcher":
          settings = { ...base, firstRunDone: false, lastScreen: "projects" };
          return settings;
        case "get_app_paths":
          return {
            enginesDir: "/data/engines",
            projectsDir: "/home/me/AYLO Projects",
            cacheDir: "/data/cache",
            logsDir: "/data/logs",
            configDir: "/config",
          };
        case "list_installed":
          return installed.map((version) => ({
            version,
            path: `/data/engines/${version}`,
            sizeBytes: 100_000_000,
            hasManual: true,
          }));
        case "pick_folder":
          return "/mnt/big/engines";
        case "running_installs":
        case "list_projects":
        case "running_processes":
          return [];
        case "get_catalog":
          return { releases: [], fetchedAt: 0, stale: false, problem: null };
        default:
          return null;
      }
    },
    { shouldMockEvents: true },
  );
  return calls;
}

/** The engines folder's Change…, the second one after the projects folder's. */
function enginesChange(): HTMLElement {
  const button = screen.getAllByRole("button", { name: "Change…" })[1];
  if (!button) throw new Error("The engines folder has no Change… button.");
  return button;
}

function renderApp() {
  render(
    <Providers>
      <App />
    </Providers>,
  );
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("SettingsPage", () => {
  it("shows the folders in use and applies a channel at once", async () => {
    const calls = backend();
    const user = userEvent.setup();
    renderApp();

    expect(await screen.findByText("/home/me/AYLO Projects")).toBeInTheDocument();
    expect(screen.getByText("/data/engines")).toBeInTheDocument();
    expect(await screen.findByText("2 versions, 200 MB")).toBeInTheDocument();

    await user.click(screen.getByRole("switch", { name: /Show nightly versions/ }));
    expect(calls).toHaveBeenCalledWith("update_settings", {
      patch: { channels: { preview: true, nightly: true } },
    });
  });

  it("asks whether the installed versions move with the engines folder", async () => {
    const calls = backend();
    const user = userEvent.setup();
    renderApp();
    await screen.findByText("2 versions, 200 MB");

    await user.click(enginesChange());

    const dialog = await screen.findByRole("dialog", { name: "Move the installed versions?" });
    await user.click(within(dialog).getByRole("button", { name: "Move them" }));
    expect(calls).toHaveBeenCalledWith("set_engines_dir", {
      dir: "/mnt/big/engines",
      moveInstalled: true,
    });
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    });
  });

  it("changes the engines folder at once when nothing is installed", async () => {
    const calls = backend([]);
    const user = userEvent.setup();
    renderApp();
    await screen.findByText("0 versions, 0 B");

    await user.click(enginesChange());

    await waitFor(() => {
      expect(calls).toHaveBeenCalledWith("set_engines_dir", {
        dir: "/mnt/big/engines",
        moveInstalled: false,
      });
    });
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("resets the launcher after a confirmation, then shows the welcome", async () => {
    const calls = backend();
    const user = userEvent.setup();
    renderApp();

    await user.click(await screen.findByRole("button", { name: "Reset…" }));
    const dialog = await screen.findByRole("dialog", { name: "Reset the launcher?" });
    expect(
      within(dialog).getByText(/Installed engines and your game folders stay on disk/),
    ).toBeInTheDocument();
    await user.click(within(dialog).getByRole("button", { name: "Reset" }));

    expect(calls).toHaveBeenCalledWith("reset_launcher", {});
    expect(await screen.findByRole("heading", { name: "Welcome to AYLO" })).toBeInTheDocument();
  });

  it("lists the third-party licenses, searchable", async () => {
    backend();
    vi.stubGlobal(
      "fetch",
      vi.fn(() =>
        Promise.resolve(
          new Response(
            JSON.stringify([
              { name: "react", version: "19.3.1", license: "MIT", source: "npm" },
              { name: "serde", version: "1.0.0", license: "MIT OR Apache-2.0", source: "crate" },
            ]),
          ),
        ),
      ),
    );
    const user = userEvent.setup();
    renderApp();

    await user.click(await screen.findByRole("button", { name: "Third-party licenses" }));
    const dialog = await screen.findByRole("dialog", { name: "Third-party licenses" });
    expect(await within(dialog).findByText("serde")).toBeInTheDocument();
    await user.type(within(dialog).getByRole("searchbox"), "apache");
    await waitFor(() => {
      expect(within(dialog).queryByText("react")).not.toBeInTheDocument();
    });
    expect(within(dialog).getByText("serde")).toBeInTheDocument();
  });
});
