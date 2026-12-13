# AYLO Launcher v1: plan

Goal: **a game developer installs one app, and from it installs the AYLO Engine, creates or opens a game, and starts
the editor in a few clicks.** The launcher is to AYLO what Unity Hub is to Unity: it manages engine versions and
projects; it never edits a game itself.

v1 is minimal but finished: few features, each one complete, fast, good-looking and pleasant to use. Anything not
needed for "install, create, open" waits for a later version ([Later](#later)).

The screens and how they behave are in [`design.md`](design.md); what the launcher reads from the engine is in
[`engine-contract.md`](engine-contract.md).

## 1. Decisions

| #   | Decision | Why |
|-----|----------|-----|
| D1  | **A separate repository**, which knows the engine only through its published releases ([`engine-contract.md`](engine-contract.md)). It never builds, links or reads the engine's code. | The engine stays free of the launcher, and each one is released on its own schedule. |
| D2  | **Tauri 2.** A Rust backend and a web frontend, shown in the system's webview. | A small binary, an interface that is easy to make beautiful, and official plugins for updates and dialogs. |
| D3  | **The Rust side does every side effect**: HTTP, hashing, extracting, the file system, starting processes, settings. The frontend only calls typed commands and listens to events. Its capabilities grant no `fs`, `shell` or `http` permission. | One place to test and to secure: a bug or an injected script in the webview cannot touch the disk. |
| D4  | **Frontend: React 19, TypeScript (strict), Vite, Tailwind CSS 4**, with Radix UI primitives for the accessible parts (dialogs, menus, tooltips). Package manager: pnpm. | A common stack that agents and contributors know, with accessible building blocks and no heavy UI kit to fight. |
| D5  | **The catalog is the GitHub Releases API** of the engine repository, without authentication. It is cached on disk with its ETag and refreshed at most every 10 minutes. Offline, the launcher shows the cache and says so. | There is no server to run: the engine's release workflow already publishes everything needed. The anonymous limit (60 requests an hour) is far away. |
| D6  | **Channels**: *Stable* (releases), *Preview* (prereleases: alpha, beta, rc, shown by default while the engine has no stable release) and *Nightly* (the rolling `nightly` release, opt-in in the settings). | A newcomer sees what works; a tester can opt in to the rest. |
| D7  | **Installs go to `<app data>/engines/<version>/`**, a folder you can change in the settings. An install is downloaded, checked against `SHA256SUMS`, extracted to a temporary folder, checked against its `manifest.json`, then renamed into place. A failed or cancelled install leaves nothing behind. | No half-installed engine, ever. |
| D8  | **The launcher keeps the list of projects** and the engine version of each one in its own data. It writes nothing into a game folder in v1. | A game folder stays what the engine defines (`project.luau`, `scripts/`, `assets/`). |
| D9  | **The launcher updates itself** with the Tauri updater: signed bundles and a `latest.json` file published on this repository's GitHub Releases. | No server needed. A VPS can mirror it later (LCH-18). |
| D10 | **English UI in v1**, with every string in one catalog so French can follow. | The engine and its manual are in English. |
| D11 | **The launcher has its own SemVer version**, `0.x` until v1 ships, independent of the engine's. | The two release on their own schedules (D1). |

## 2. Scope of v1

In:

- Engine versions: browse by channel, install with progress and cancel, set a default, uninstall, see the disk space used.
- Projects:
  - create one from a template of an installed engine;
  - add an existing game folder (it must hold a `project.luau`);
  - search, sort, remove from the list;
  - open in the editor, run the game, show the folder;
  - change the engine version of a project.
- First run: welcome, install the latest engine in one click, create the first project.
- Learn: open the online manual, the offline manual of an installed engine, and the templates.
- Settings: install folder, default projects folder, channels, theme, launcher updates, logs folder, about.
- The launcher's own updates, and its releases for Linux, macOS and Windows.

Out of v1, see [Later](#later): accounts, a store, cloud sync, news feeds, export from the launcher, multiple editors
open at once tracked by the launcher, and mobile.

## 3. Tasks

| Id     | Task | Blocked by | Priority | Size |
|--------|------|------------|----------|------|
| LCH-01 | Scaffold the Tauri 2 + React app and the repository tooling | none | P0 | M |
| LCH-02 | CI: lint, type-check, test and build on Linux, macOS and Windows | LCH-01 | P0 | M |
| LCH-03 | Design system: tokens, themes, base components, toasts | LCH-01 | P0 | L |
| LCH-04 | App shell: window, sidebar navigation, routing, keyboard shortcuts | LCH-03 | P0 | M |
| LCH-05 | Settings store and app paths (Rust) | LCH-01 | P0 | S |
| LCH-06 | Engine catalog: releases, channels, assets for this OS, offline cache (Rust) | LCH-05 | P0 | M |
| LCH-07 | Engine installer: download, verify, extract, install, uninstall (Rust) | LCH-06 | P0 | L |
| LCH-08 | Projects store: add, validate, list, remove, engine per project (Rust) | LCH-05 | P0 | M |
| LCH-09 | Create a project from a template (Rust) | LCH-07, LCH-08 | P0 | S |
| LCH-10 | Launch the editor and the game, and report failures (Rust) | LCH-07, LCH-08 | P0 | M |
| LCH-11 | Installs screen | LCH-04, LCH-07 | P0 | M |
| LCH-12 | Projects screen | LCH-04, LCH-08, LCH-10 | P0 | M |
| LCH-13 | New project dialog | LCH-09, LCH-12 | P0 | M |
| LCH-14 | First-run welcome | LCH-11, LCH-13 | P1 | M |
| LCH-15 | Settings and Learn screens | LCH-04, LCH-05, LCH-07 | P1 | M |
| LCH-16 | Launcher self-update and release workflow | LCH-02 | P1 | L |
| LCH-17 | UX and accessibility pass, docs, v1.0.0 | LCH-14, LCH-15, LCH-16 | P1 | M |
| LCH-18 | Download page and update mirror on the VPS | LCH-16 | P3 | M |

In order: each step needs only the ones above it.

| Step | Tasks |
|------|-------|
| 1 | LCH-01 |
| 2 | LCH-02, LCH-03, LCH-05 |
| 3 | LCH-04 (03), LCH-06 (05), LCH-08 (05), LCH-16 (02) |
| 4 | LCH-07 (06), LCH-18 (16) |
| 5 | LCH-09 (07, 08), LCH-10 (07, 08), LCH-11 (04, 07), LCH-15 (04, 05, 07) |
| 6 | LCH-12 (04, 08, 10) |
| 7 | LCH-13 (09, 12) |
| 8 | LCH-14 (11, 13) |
| 9 | LCH-17 (14, 15, 16) |

The detail of each task (what to build, acceptance criteria) is in its issue. Its Rust part has unit tests. Its screen
follows [`design.md`](design.md), with every state covered: loading, empty, error and offline.

### Later

- A light mode polished as much as the dark one, and themes.
- French, then other languages (D10).
- News from the engine (its release notes, shown inside the launcher).
- Export a game from the launcher (`aylo-export`).
- Templates downloaded on their own, without installing an engine.
- Projects grouped by folder, and tags.
- A tray icon and deep links (`aylo://open?project=...`).
