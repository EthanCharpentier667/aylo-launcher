---
name: aylo-engine-contract
description: Rules for any launcher code that reads, downloads, verifies, installs, lists or starts the AYLO Engine, or reads a game folder - the engine's releases, zips, manifest.json, SHA256SUMS, aylo-editor and aylo-runtime. Use when touching src-tauri/src/catalog, install, launch or projects, when asked "how does the launcher know X about the engine", or when the launcher needs something the engine does not publish yet.
---

# The engine contract

The launcher knows the AYLO Engine only through `docs/engine-contract.md`: its releases, their assets, the layout of
the zip, `manifest.json`, the commands that start the editor and the game, and what a game folder is. **That page is
the only truth.** Read it before you write code that touches the engine, every time: it changes as the engine does.

## Rules

1. **Never look inside the engine to decide behaviour.** Do not clone, build or read its source code, and do not
   depend on a file of the zip that the contract does not list. A detail you found by looking breaks silently the day
   the engine changes it.
2. **Need more? Ask the engine.** If the launcher needs something the contract does not give (a new field in
   `manifest.json`, a flag, a file in the zip), stop and:
   1. Open an issue in the engine repository, `[Release] <what the launcher needs>`, saying why the launcher needs
      it and the exact shape you propose (`gh issue create -R EthanCharpentier667/Aylo-Engine ...`). Ask the user
      first, since that repository is outside this one.
   2. Block this repository's task on it, and link the engine issue in its body.
   3. Once the engine ships it, add it to `docs/engine-contract.md` in the same pull request that uses it, with the
      engine version that brought it.
3. **Defensive by default.** The network and the disk are input:
   - Check the zip against `SHA256SUMS` before extracting it, and every file against `manifest.json` after.
   - Refuse a path that leaves the target folder (zip slip), an unexpected `name`, `platform` or `arch`, and a
     version that is not SemVer.
   - Never trust a tag name as a version: a nightly's version is in its asset's name.
4. **Versions are SemVer.** Compare them with the `semver` crate, never as strings: `0.1.0-alpha.10` comes after
   `0.1.0-alpha.9`, and a prerelease comes before its release.
5. **Platforms.** Pick the asset for the running OS and CPU (`linux`, `macos`, `windows`; `x86_64`, `arm64`).
   Executables have `.exe` on Windows. Keep Unix permissions and symbolic links when extracting.
6. **Game folders are the user's.** A game is a folder with a `project.luau`. Never parse `project.luau`. Never
   write into a game folder except when creating one from a template, and never delete one.
7. **Starting processes.** Start the editor and the game detached, with the game folder as working directory, and
   their output in a log file per run. Report a quick non-zero exit with the end of its log.

## Tests

The Rust modules that apply the contract are tested without the network:

- catalog parsing, from recorded API answers under `src-tauri/tests/fixtures/`;
- verification and extraction, from small zips the tests build, including a bad checksum, a zip slip, a missing
  file and a symbolic link;
- version ordering;
- asset selection for each OS and CPU.

When the contract changes, update the fixtures in the same pull request.
