---
name: commit-split
description: Split pending changes into atomic Conventional Commits in the AYLO Launcher repository and commit them. Use when committing, when asked to "commit", "split the commits", "write the commit messages", or before pushing a branch with several changes.
---

# Atomic commits

Commit only when the task or the run allows it (autonomous runs do; an interactive request to commit does). Never add
a `Co-Authored-By` trailer or any AI attribution line.

## Message

`<type>(<scope>): <lowercase summary>`, with the types `feat`, `fix`, `chore`, `style`, `refactor`, `docs`, `test`,
`ci` and `build`. The scope is the area: `catalog`, `install`, `projects`, `launch`, `settings`, `ui`, `shell`,
`updater`, `ci`, `skills`...

Every commit has a body, after a blank line, saying what was done and why:
`git commit -m "<subject>" -m "<body>"`.

## Branches

`<type>/<area>/<name>` in kebab-case (`feat/install/verify-checksums`), merged into `main` through pull requests. Never
commit on `main`: branch first.

## Method

1. List every changed or new file (`git status`, `git diff --stat`).
2. For each one, ask whether it works and makes sense on its own. A file that does (a helper, a type, a component of
   the design system, a dependency change) gets its own commit, made before the code that uses it, so every commit
   builds and the history reads bottom-up.
3. Group files only when they cannot exist apart: a component and its styles, a command and its registration in
   `lib.rs` and its capability, a dependency and its lockfile (`package.json` with `pnpm-lock.yaml`, `Cargo.toml`
   with `Cargo.lock`).
4. Tests go in their own `test(...)` commit, after the code they cover. Never mix unrelated concerns (a feature, a
   refactor, a formatting pass) in one commit.
5. With more than one commit, write the list (subject and files of each) before running them.
6. Stage by path (`git add <files>`), never `git add -A` or `git add .`, and check with `git diff --cached --stat`.
7. Format first (`pnpm format`, `cargo fmt`). Never commit build output (`dist/`, `src-tauri/target/`), secrets
   (`.env`, signing keys) or generated schemas that the build makes (`src-tauri/gen/`).

## After

Read `git log --oneline main..HEAD` as the reviewer will: each line tells one thing, in dependency order. Then
run `verify`, and `open-pr` when the work is ready for review.
