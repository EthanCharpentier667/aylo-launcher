# AYLO Launcher

The desktop app to get started with the [AYLO Engine](https://github.com/EthanCharpentier667/Aylo-Engine): install
engine versions, create and open your games, and start the editor, in a few clicks.

> Status: in development. The v1 plan is in [`docs/plan.md`](docs/plan.md), and its tasks are the issues of this
> repository.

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
