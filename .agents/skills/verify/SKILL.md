---
name: verify
description: Verify a change in the AYLO Launcher against the definition of done before reporting it finished or opening a pull request - frontend lint, type-check and tests, Rust fmt, clippy and tests, a look at the running app for UI changes, and the docs. Use when you finished editing, when asked to "check", "verify", "test", "lint" or "make sure it builds", before committing or opening a pull request, and whenever you are about to say a task is done.
---

# Verify a change

The definition of done of `AGENTS.md`, as commands. Run them from the repository root, in this order, and report what
each one really gave. CI runs the same checks on Linux, macOS and Windows.

## 1. Frontend

```sh
pnpm install --frozen-lockfile
pnpm lint
pnpm typecheck
pnpm test
pnpm format --check
```

## 2. Rust

```sh
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

New logic has a test: a Rust unit test, or a Vitest test for a hook or a helper of the frontend.

## 3. The running app (for a change that shows)

`pnpm tauri dev`, then follow the review of the `launcher-ux` skill: every state, both themes, the keyboard only, the
smallest window. Put the screenshots in the pull request.

## 4. Docs

- A change of behaviour or of a screen updates `docs/design.md`.
- A new reliance on the engine updates `docs/engine-contract.md` (`aylo-engine-contract` skill).
- A decision that differs from `docs/plan.md` updates the plan, and the pull request says why.

## Report faithfully

- Say which steps you ran and the result of each: pass, fail, or not run with the reason (no display, tool missing,
  platform).
- Never write "builds" or "tests pass" for a step you did not run. Report a failure with its first error, and name a
  failure that was already there as such.
- Say which checks are left to CI (the other platforms).
