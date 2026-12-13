# AYLO Launcher

The desktop app to get started with the [AYLO Engine](https://github.com/EthanCharpentier667/Aylo-Engine): install
engine versions, create and open your games, and start the editor, in a few clicks.

> Status: in development. The v1 plan is in [`docs/plan.md`](docs/plan.md), and its tasks are the issues of this
> repository.

## Installing

Download the file for your system from the latest [release](https://github.com/EthanCharpentier667/aylo-launcher/releases/latest):
the `.dmg` on macOS, the `-setup.exe` on Windows, the `.AppImage` or the `.deb` on Linux. The launcher then updates
itself.

The builds are not signed with an Apple or a Microsoft certificate yet, so the first start asks for a confirmation:

- **macOS**: if it says the app "cannot be opened" or "is damaged", open *System Settings > Privacy & Security* and
  choose *Open Anyway* under the message about AYLO Launcher. Or run
  `xattr -dr com.apple.quarantine "/Applications/AYLO Launcher.app"` once.
- **Windows**: SmartScreen says "Windows protected your PC": choose *More info*, then *Run anyway*.
- **Linux**: make the AppImage executable (`chmod +x`) before starting it.

Updates are signed with the launcher's own key and checked before they install. How releases are made:
[`docs/release.md`](docs/release.md).

## Develop

Needs Node 24.15 or later (`.nvmrc`), pnpm, Rust (`rust-toolchain.toml`) and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) of your OS.

```sh
pnpm install
pnpm tauri dev
```

The checks are listed in [`AGENTS.md`](AGENTS.md#commands).

## What it does (v1)

- **Engine versions**: browse the stable, preview and nightly builds, install them with one click (checked, and
  cancellable), and choose your default.
- **Projects**: create a game from a template, add an existing folder, find it again, and open it in the editor or run
  it.
- **Learn**: the manual, online or offline, and the Quickstart game.
- **Updates itself**, on Linux, macOS and Windows.

## Docs

- [`docs/plan.md`](docs/plan.md): decisions, scope, tasks.
- [`docs/design.md`](docs/design.md): screens and UX rules.
- [`docs/engine-contract.md`](docs/engine-contract.md): what the launcher relies on from the engine.
- [`AGENTS.md`](AGENTS.md): how to work in this repository, for people and agents.

## Stack

Tauri 2 (Rust) · React 19 · TypeScript · Vite · Tailwind CSS 4 · Radix UI.
