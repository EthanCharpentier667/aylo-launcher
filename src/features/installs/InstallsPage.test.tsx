import { mockIPC } from "@tauri-apps/api/mocks";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { Providers } from "@/app/Providers";
import type { Catalog, EngineRelease } from "@/lib/catalog";
import type { InstalledEngine } from "@/lib/install";
import type { Settings } from "@/lib/settings";
import { InstallsPage } from "./InstallsPage";

const settings: Settings = {
  version: 1,
  theme: "dark",
  projectsDir: null,
  enginesDir: null,
  channels: { preview: true, nightly: false },
  lastScreen: "installs",
  firstRunDone: true,
  defaultEngine: "0.1.0",
  projectsView: "grid",
  projectsSort: "recent",
  installUpdatesOnQuit: true,
};

function release(version: string, available = true): EngineRelease {
  return {
    version,
    channel: version.includes("-") ? "preview" : "stable",
    tag: `v${version}`,
    publishedAt: "2026-12-01T10:00:00Z",
    notesUrl: "",
    asset: available ? { name: "x.zip", url: "", size: 83_000_000, checksumsUrl: "" } : null,
    unavailable: available ? null : "No build for Linux on arm64.",
  };
}

function installed(version: string): InstalledEngine {
  return {
    version,
    path: `/engines/${version}`,
    sizeBytes: 250_000_000,
    platform: "macos",
    arch: "arm64",
    commit: null,
    hasManual: true,
  };
}

interface Backend {
  catalog?: Partial<Catalog> | "offline";
  engines?: InstalledEngine[];
  projects?: { name: string; engine: string }[];
}

function backend({ catalog = {}, engines = [], projects = [] }: Backend) {
  const calls = vi.fn();
  mockIPC(
    (command, args) => {
      calls(command, args);
      switch (command) {
        case "get_settings":
          return settings;
        case "running_installs":
          return [];
        case "list_installed":
          return engines;
        case "list_projects":
          return projects.map((p, i) => ({ id: String(i), path: "/g", ...p }));
        case "uninstall_engine":
          return null;
        case "get_catalog":
          if (catalog === "offline") {
            // eslint-disable-next-line @typescript-eslint/only-throw-error
            throw { kind: "offline", message: "GitHub cannot be reached." };
          }
          return {
            releases: [],
            fetchedAt: Date.UTC(2026, 11, 13, 9),
            stale: false,
            problem: null,
            platform: { os: "macos", arch: "arm64" },
            hasStable: true,
            ...catalog,
          };
        default:
          return undefined;
      }
    },
    { shouldMockEvents: true },
  );
  return calls;
}

function renderPage() {
  render(
    <Providers>
      <InstallsPage />
    </Providers>,
  );
}

describe("InstallsPage", () => {
  it("lists the installed versions and the ones to install", async () => {
    backend({
      catalog: { releases: [release("0.2.0"), release("0.1.0"), release("0.1.0-beta.1", false)] },
      engines: [installed("0.1.0")],
    });
    renderPage();

    const installedSection = await screen.findByRole("region", { name: "Installed" });
    expect(await within(installedSection).findByText("0.1.0")).toBeInTheDocument();
    expect(within(installedSection).getByText("Default")).toBeInTheDocument();
    expect(within(installedSection).getByText("250 MB")).toBeInTheDocument();

    const available = screen.getByRole("region", { name: "Available" });
    expect(await within(available).findByRole("button", { name: "Install 0.2.0" })).toBeEnabled();
    expect(within(available).queryByText("0.1.0")).not.toBeInTheDocument();
    expect(within(available).getByRole("button", { name: "Install 0.1.0-beta.1" })).toBeDisabled();
    expect(within(available).getByText("No build for Linux on arm64.")).toBeInTheDocument();
  });

  it("invites to install when nothing is installed", async () => {
    backend({ catalog: { releases: [release("0.1.0")] } });
    renderPage();

    expect(await screen.findByText("No engine installed yet")).toBeInTheDocument();
  });

  it("shows why the list could not load, with Retry", async () => {
    const calls = backend({ catalog: "offline" });
    const user = userEvent.setup();
    renderPage();

    expect(await screen.findByText(/GitHub cannot be reached/)).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Retry" }));
    await waitFor(() => {
      expect(calls).toHaveBeenCalledWith("get_catalog", { force: true });
    });
  });

  it("says when the list comes from the cache", async () => {
    backend({
      catalog: {
        releases: [release("0.1.0")],
        stale: true,
        problem: { kind: "offline", message: "GitHub cannot be reached." },
      },
    });
    renderPage();

    expect(await screen.findByText(/You are offline. This list is from/)).toBeInTheDocument();
  });

  it("names the projects that use a version before uninstalling it", async () => {
    const calls = backend({
      catalog: { releases: [release("0.1.0")] },
      engines: [installed("0.1.0")],
      projects: [
        { name: "Space Game", engine: "0.1.0" },
        { name: "Other", engine: "0.2.0" },
      ],
    });
    const user = userEvent.setup();
    renderPage();

    await user.click(await screen.findByRole("button", { name: "More actions for 0.1.0" }));
    await user.click(await screen.findByRole("menuitem", { name: "Uninstall" }));

    const dialog = await screen.findByRole("dialog", { name: "Uninstall 0.1.0?" });
    expect(within(dialog).getByText("Space Game")).toBeInTheDocument();
    expect(within(dialog).queryByText("Other")).not.toBeInTheDocument();
    expect(within(dialog).getByRole("button", { name: "Cancel" })).toHaveFocus();

    await user.click(within(dialog).getByRole("button", { name: "Uninstall" }));
    await waitFor(() => {
      expect(calls).toHaveBeenCalledWith("uninstall_engine", { version: "0.1.0" });
    });
    expect(await screen.findByText("0.1.0 uninstalled")).toBeInTheDocument();
  });
});
