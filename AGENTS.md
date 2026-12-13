# AGENTS.md

Instructions for AI agents (Claude Code, Codex) working in this repository. `CLAUDE.md` is a symlink to this file.

## What this is

The **AYLO Launcher**: a desktop app (Tauri 2, Rust and React) that installs versions of the
[AYLO Engine](https://github.com/EthanCharpentier667/Aylo-Engine), creates and opens game projects, and starts the
editor. It is to AYLO what Unity Hub is to Unity. It contains no engine code and never edits a game.

Read before working:

- `docs/plan.md`: the decisions (D1 to D11), the scope of v1 and the tasks (LCH-01 to LCH-18).
- `docs/design.md`: the screens, their states and the UX rules.
- `docs/engine-contract.md`: everything the launcher may rely on from the engine. Nothing else.

## Layout

The layout planned by LCH-01:

```
src/              the frontend: React 19 + TypeScript (strict) + Vite + Tailwind CSS 4
  app/            shell, routing, providers
  features/       one folder per screen or feature (projects, installs, learn, settings, welcome)
  components/ui/  the design system (LCH-03)
  lib/            typed wrappers of the Tauri commands and events, and helpers
  i18n/           the string catalog (English in v1)
src-tauri/        the backend: Rust
  src/lib.rs      the builder: plugins, state, the list of commands
  src/commands/   the #[tauri::command] functions: thin, they call the modules below
  src/catalog/    engine releases (LCH-06)
  src/install/    download, verify, extract (LCH-07)
  src/projects/   the project list and templates (LCH-08, LCH-09)
  src/launch/     starting the editor and the game (LCH-10)
  src/settings/   settings and app paths (LCH-05)
  capabilities/   the permissions of the webview: core and the updater only
docs/             plan, design, engine contract
```

## Rules

1. **The engine is a black box** (D1). Rely only on `docs/engine-contract.md`. Never clone, build or read the
   engine's source to decide how the launcher behaves. If the launcher needs more, file an issue in the engine
   repository and update the contract once it ships (`aylo-engine-contract` skill).
2. **Rust does every side effect** (D3): HTTP, the file system, hashing, extracting, processes, settings. The frontend
   calls typed commands (`src/lib/`) and listens to events. Never grant the webview the `fs`, `shell` or `http`
   permissions.
3. **No half states.** An install, an uninstall or a project creation either completes or leaves nothing behind:
   work in a temporary folder, then rename it into place.
4. **Errors are values.** A command returns `Result<T, AppError>`, where `AppError` is a serialisable enum with a
   stable `kind` and a message a user can read. No `unwrap()` or `expect()` outside tests and the start-up code. The
   frontend shows every error, never swallows one.
5. **Never write into a game folder** except when creating it from a template (D8). Never delete one: *Remove from
   list* only forgets it.
6. **Every screen covers every state**: loading, empty, error, offline, plus what `docs/design.md` lists for it. UI
   strings go through the catalog (`src/i18n/`), not inline.
7. **Accessible.** Use the Radix primitives for dialogs, menus and tooltips. Focus is visible, contrast is AA, and
   "reduce motion" is respected.
8. **Portable.** Linux, macOS and Windows: paths through `std::path` and Tauri's path API, never string concatenation
   with `/`. Executables have `.exe` on Windows.
9. **No secrets in the repository.** The updater's private key and its password live in the CI secrets only.

## Commands

Toolchains are pinned: Node in `.nvmrc` and `.tool-versions` (Node 24.15 or later; Vitest and jsdom need it), pnpm
in `package.json` (`packageManager`), Rust in `rust-toolchain.toml`.

- Install: `pnpm install`. Run: `pnpm tauri dev`. Build: `pnpm tauri build`.
- Frontend checks: `pnpm lint`, `pnpm typecheck`, `pnpm test` (Vitest), `pnpm format` (Prettier; `pnpm format:check`
  only checks). Prettier skips Markdown: the docs are wrapped by hand.
- Rust checks, in `src-tauri/`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.

## CI

`.github/workflows/ci.yml` runs on every pull request and push to `main`: the job `Frontend` (lint, type-check, tests,
format) on Linux, and the jobs `Rust` (fmt, clippy, tests) and `Build` (a debug build without bundles) on Linux, macOS
and Windows. Dependabot proposes npm, cargo and Actions updates weekly, grouped.

`.github/workflows/release.yml` runs on a `v*` tag: it checks that the tag matches the versions, builds and signs the
bundles of the three platforms and drafts a GitHub Release with `latest.json`. Publishing it is a person's decision
(`docs/release.md`).

The branch protection of `main` should require these checks (the owner sets them): `Frontend`,
`Rust (ubuntu-22.04)`, `Rust (macos-latest)`, `Rust (windows-latest)`, `Build (ubuntu-22.04)`, `Build (macos-latest)`,
`Build (windows-latest)`.

## Definition of done

Before calling a task finished, run the `verify` skill and report the result faithfully:

1. The frontend checks pass: lint, type-check, tests.
2. The Rust checks pass: fmt, clippy without warnings, tests. New logic has a test.
3. A change to the UI was looked at running (`pnpm tauri dev`), in the dark and the light theme, with the keyboard
   only, and in each of its states.
4. The docs say what changed: `docs/design.md` for a change of behaviour, `docs/engine-contract.md` for a new
   reliance on the engine.

If a step cannot be run, say so; never claim it done.

## Autonomy

- **Free, never ask:** read, edit, build, test, lint, create local branches.
- **Autonomous runs** (auto mode, or the prompt says so) may also commit, push feature branches, open **draft** pull
  requests and create or edit issues.
- **Ask only for:** a design fork the docs do not settle (give the options and a recommendation); anything
  destructive or hard to undo (merging, force-pushing a shared branch, deleting branches, issues or releases, touching
  `main`, publishing a release); anything outside this repository.

## Git, pull requests, issues

- Commits: Conventional Commits `<type>(<scope>): <lowercase summary>` (`feat`, `fix`, `chore`, `style`, `refactor`,
  `docs`, `test`, `ci`, `build`). Each commit is atomic and has a body; files are staged by path; tests go in their own
  `test(...)` commit. Details in the `commit-split` skill.
- Branches: `<type>/<area>/<name>` in kebab-case, merged into `main` by pull request. Never push to `main`, never merge.
- Pull requests are drafts made from the template, one per issue (`open-pr` skill).
- Issues are titled `[Area] LCH-NN: <summary>` for the plan's tasks and `[Area] <summary>` otherwise, and live in
  this repository (`plan-issues` skill).
- No `Co-Authored-By` or other AI attribution in commits or pull requests.

## Skills

In `.agents/skills/` (`.claude/skills/` links to it). **When a task matches a row, invoke the skill before doing it.**

| When you... | Invoke |
|---|---|
| build or change a screen, a component or a style | `launcher-ux`, which applies `frontend-design` |
| write React code | `vercel-react-best-practices` (its Next.js and server rules do not apply: this is a Vite app with no server) |
| write Rust commands, IPC, capabilities, plugins, the updater or bundling | `tauri-v2` |
| touch anything that reads, downloads, installs or starts the engine | `aylo-engine-contract` |
| finish a change, or are about to say "done" | `verify` |
| commit | `commit-split` |
| open or update a pull request | `open-pr` |
| file issues, an epic, dependencies | `plan-issues` |

`frontend-design`, `vercel-react-best-practices` and `tauri-v2` come from [skills.sh](https://skills.sh) and are
pinned in `skills-lock.json` (`npx skills install` restores them, `npx skills update` updates them). The other skills
belong to this repository.
