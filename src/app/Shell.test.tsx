import { mockIPC } from "@tauri-apps/api/mocks";
import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { Settings } from "@/lib/settings";
import { App } from "./App";
import { Providers } from "./Providers";
import { isMac } from "./shortcuts";

const defaults: Settings = {
  version: 1,
  theme: "dark",
  projectsDir: null,
  enginesDir: null,
  channels: { preview: false, nightly: false },
  lastScreen: "projects",
  firstRunDone: true,
  defaultEngine: null,
  projectsView: "grid",
  projectsSort: "recent",
  installUpdatesOnQuit: true,
};

function backend(settings: Partial<Settings> = {}, failSettings = false) {
  let current = { ...defaults, ...settings };
  const updates = vi.fn();
  mockIPC(
    (command, args) => {
      if (command === "ping") return { version: "0.1.0" };
      if (command === "running_installs") return [];
      if (command === "list_installed") return [];
      if (command === "list_projects" || command === "running_processes") return [];
      if (command === "get_catalog") {
        return {
          releases: [],
          fetchedAt: 0,
          stale: false,
          problem: null,
          platform: null,
          hasStable: false,
        };
      }
      if (command === "get_settings") {
        if (failSettings) {
          // Tauri rejects with the serialised AppError, a plain object.
          // eslint-disable-next-line @typescript-eslint/only-throw-error
          throw { kind: "io", message: "Permission denied." };
        }
        return current;
      }
      if (command === "update_settings") {
        const patch = (args as { patch: Partial<Settings> }).patch;
        updates(patch);
        current = { ...current, ...patch };
        return current;
      }
      return undefined;
    },
    { shouldMockEvents: true },
  );
  return updates;
}

function renderApp() {
  render(
    <Providers>
      <App />
    </Providers>,
  );
}

const mod = isMac ? { metaKey: true } : { ctrlKey: true };

describe("Shell", () => {
  it("opens on the last screen", async () => {
    backend({ lastScreen: "learn" });
    renderApp();

    expect(await screen.findByRole("heading", { level: 1, name: "Learn" })).toBeInTheDocument();
    expect(screen.getByRole("link", { name: /Learn/ })).toHaveAttribute("aria-current", "page");
  });

  it("navigates with the mouse and remembers the screen", async () => {
    const user = userEvent.setup();
    const updates = backend();
    renderApp();

    await user.click(await screen.findByRole("link", { name: /Installs/ }));

    expect(screen.getByRole("heading", { level: 1, name: "Installs" })).toBeInTheDocument();
    await waitFor(() => {
      expect(updates).toHaveBeenCalledWith({ lastScreen: "installs" });
    });
  });

  it("navigates with the keyboard", async () => {
    const user = userEvent.setup();
    backend();
    renderApp();
    await screen.findByRole("heading", { level: 1, name: "Projects" });

    await user.tab();
    await user.tab();
    expect(screen.getByRole("link", { name: /Installs/ })).toHaveFocus();
    await user.keyboard("{Enter}");

    expect(screen.getByRole("heading", { level: 1, name: "Installs" })).toBeInTheDocument();
  });

  it("navigates with the shortcuts, but not while typing", async () => {
    backend();
    renderApp();
    await screen.findByRole("heading", { level: 1, name: "Projects" });

    act(() => {
      fireEvent.keyDown(window, { key: "3", ...mod });
    });
    expect(screen.getByRole("heading", { level: 1, name: "Learn" })).toBeInTheDocument();

    act(() => {
      fireEvent.keyDown(window, { key: ",", ...mod });
    });
    expect(screen.getByRole("heading", { level: 1, name: "Settings" })).toBeInTheDocument();

    const field = document.createElement("input");
    document.body.append(field);
    act(() => {
      fireEvent.keyDown(field, { key: "1", ...mod });
    });
    expect(screen.getByRole("heading", { level: 1, name: "Settings" })).toBeInTheDocument();
    field.remove();
  });

  it("shows the launcher version", async () => {
    backend();
    renderApp();
    expect(await screen.findByText("Version 0.1.0")).toBeInTheDocument();
  });

  it("opens on Projects and says so when the settings cannot be read", async () => {
    const user = userEvent.setup();
    backend({}, true);
    renderApp();

    expect(await screen.findByRole("alert")).toHaveTextContent("Permission denied.");
    expect(screen.getByRole("heading", { level: 1, name: "Projects" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Retry" })).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Retry" }));
  });
});
