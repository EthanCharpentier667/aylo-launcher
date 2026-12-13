import { mockIPC } from "@tauri-apps/api/mocks";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { App } from "@/app/App";
import { Providers } from "@/app/Providers";
import type { Settings } from "@/lib/settings";

const settings: Settings = {
  version: 1,
  theme: "dark",
  projectsDir: "/home/me/AYLO Projects",
  enginesDir: null,
  channels: { preview: false, nightly: false },
  lastScreen: "learn",
  firstRunDone: true,
  defaultEngine: "0.2.0",
  projectsView: "grid",
  projectsSort: "recent",
  installUpdatesOnQuit: true,
};

function backend(hasManual: boolean) {
  const calls = vi.fn();
  mockIPC(
    (command, args) => {
      calls(command, args);
      switch (command) {
        case "ping":
          return { version: "0.1.0" };
        case "get_settings":
          return settings;
        case "list_installed":
          return [{ version: "0.2.0", path: "/e/0.2.0", sizeBytes: 1, hasManual }];
        case "list_templates":
          return [
            { id: "game", name: "Empty game", description: "" },
            { id: "star_catcher", name: "Star Catcher", description: "" },
          ];
        case "running_installs":
        case "list_projects":
        case "running_processes":
          return [];
        case "check_project_name":
          return "/x";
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

const MANUAL = "https://ethancharpentier667.github.io/Aylo-Engine/";

describe("LearnPage", () => {
  it("opens the online manual and its key pages in the browser", async () => {
    const calls = backend(true);
    const user = userEvent.setup();
    renderApp();

    await user.click(await screen.findByRole("button", { name: "Open the manual" }));
    expect(calls).toHaveBeenCalledWith("open_url", { url: MANUAL });
    await user.click(screen.getByRole("button", { name: /^Quickstart/ }));
    expect(calls).toHaveBeenCalledWith("open_url", { url: `${MANUAL}quickstart/` });
  });

  it("opens the offline manual of the default engine when it has one", async () => {
    const calls = backend(true);
    const user = userEvent.setup();
    renderApp();

    expect(
      await screen.findByText("The manual of AYLO 0.2.0, readable without the internet."),
    ).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Open offline" }));
    expect(calls).toHaveBeenCalledWith("open_manual", { version: "0.2.0" });
  });

  it("says when the engine has no offline manual", async () => {
    backend(false);
    renderApp();

    expect(
      await screen.findByText("AYLO 0.2.0 has no offline manual. Read it online instead."),
    ).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Open offline" })).not.toBeInTheDocument();
  });

  it("creates a project from the Quickstart template", async () => {
    backend(true);
    const user = userEvent.setup();
    renderApp();

    await user.click(await screen.findByRole("button", { name: "Create from the Quickstart" }));
    const dialog = await screen.findByRole("dialog", { name: "New project" });
    expect(await within(dialog).findByRole("radio", { name: /Star Catcher/ })).toBeChecked();
  });
});
