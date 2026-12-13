import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { App } from "@/app/App";
import { Providers } from "@/app/Providers";
import type { Settings } from "@/lib/settings";
import type { UpdateStatus } from "@/lib/updater";

const settings: Settings = {
  version: 1,
  theme: "dark",
  projectsDir: null,
  enginesDir: null,
  channels: { preview: false, nightly: false },
  lastScreen: "settings",
  firstRunDone: true,
  defaultEngine: null,
  projectsView: "grid",
  projectsSort: "recent",
  installUpdatesOnQuit: true,
};

function backend(status: UpdateStatus, checked: UpdateStatus = status) {
  const calls = vi.fn();
  mockIPC(
    (command, args) => {
      calls(command, args);
      switch (command) {
        case "ping":
          return { version: "0.1.0" };
        case "get_settings":
          return settings;
        case "update_settings":
          return { ...settings, ...(args as { patch: Partial<Settings> }).patch };
        case "update_status":
          return status;
        case "check_for_update":
          return checked;
        case "install_update":
          // The launcher restarts: the call never answers.
          return new Promise(() => undefined);
        case "running_installs":
        case "list_installed":
        case "list_projects":
        case "running_processes":
          return [];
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

describe("UpdatesSection", () => {
  it("checks now, and follows the status as it changes", async () => {
    const calls = backend({ state: "idle" });
    const user = userEvent.setup();
    renderApp();

    expect(await screen.findByText("Not checked since the launcher started.")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Check now" }));
    expect(calls).toHaveBeenCalledWith("check_for_update", {});

    await act(() =>
      emit("update-status", { state: "downloading", version: "0.2.0", received: 50, total: 100 }),
    );
    expect(await screen.findByText("Downloading 0.2.0")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Check now" })).toBeDisabled();
  });

  it("offers to install a ready update, shows its notes, and marks the sidebar", async () => {
    const calls = backend({
      state: "ready",
      version: "0.2.0",
      notes: "Faster installs.\nA new Learn screen.",
      date: null,
    });
    const user = userEvent.setup();
    renderApp();

    expect(
      await screen.findByText("Version 0.2.0 is downloaded and ready to install."),
    ).toBeInTheDocument();
    expect(screen.getByText(/Faster installs\./)).toBeInTheDocument();
    expect(screen.getByText("An update is ready")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Install and restart" }));
    expect(calls).toHaveBeenCalledWith("install_update", {});
  });

  it("says why the last check failed", async () => {
    backend({
      state: "failed",
      error: { kind: "offline", message: "You seem to be offline." },
      checkedAt: Date.now(),
    });
    renderApp();

    expect(
      await screen.findByText(/The last check failed .*: You seem to be offline\./),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Check now" })).toBeEnabled();
  });

  it("turns installing on quit off at once", async () => {
    const calls = backend({ state: "upToDate", checkedAt: Date.now() });
    const user = userEvent.setup();
    renderApp();

    expect(await screen.findByText(/You have the latest version\./)).toBeInTheDocument();
    await user.click(screen.getByRole("switch", { name: /Install updates when I quit/ }));
    expect(calls).toHaveBeenCalledWith("update_settings", {
      patch: { installUpdatesOnQuit: false },
    });
  });
});
