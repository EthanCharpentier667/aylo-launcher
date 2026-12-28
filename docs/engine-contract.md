# What the launcher relies on from the engine

The launcher knows the AYLO Engine only through what the engine publishes. This page lists that contract. Anything
not listed here is the engine's private business: never depend on it, never read the engine's source to find out. If
the launcher needs something more, open an issue in the engine repository
([EthanCharpentier667/Aylo-Engine](https://github.com/EthanCharpentier667/Aylo-Engine)) and add it here once it ships.

Checked against engine `0.2.4-alpha.1` (December 2026). The engine documents its package in
`docs/release/package.md` and its release workflow in `.github/workflows/release.yml`.

## The contract number

This page describes the contract **1**. The engine raises the number when a launcher that knows only the current one
could no longer install a version or start it: an asset or a program renamed, a folder moved, an argument changed.
`SUPPORTED` in `src-tauri/src/catalog/contract.rs` is the highest one this launcher knows; raise it with the code and
the page that follow the new one.

- From 0.2.4, a release has an asset named `launcher-contract-<number>.txt`. Read the number from the name, before
  anything else of the release: a version with a higher number is shown unavailable, *This version needs a newer
  launcher*, and is never downloaded. The content of the file is for people.
- `manifest.json` has the same number, `launcher_contract`: check it after extracting, before the version is moved into
  place.
- A release without the asset and a manifest without the field follow the contract 1.

## Releases

- The repository is `EthanCharpentier667/Aylo-Engine`. Read its releases with
  `GET https://api.github.com/repos/EthanCharpentier667/Aylo-Engine/releases`, anonymously.
- **Versions.** A version tag is `v<MAJOR>.<MINOR>.<PATCH>[-<prerelease>]`, for example `v0.1.0-alpha.1`. A release
  with a prerelease part is marked `prerelease: true` on GitHub. Compare versions with SemVer, never as strings.
- **Drafts.** The workflow creates a release as a draft, and a human publishes it. The anonymous API never returns
  drafts, so the launcher never sees an unreviewed build.
- **Nightly.** The tag `nightly` is a prerelease that is replaced after every merge to `main`. Its assets are named
  with the version `<base>-nightly.<commit>`, for example `0.1.0-alpha.1-nightly.1681c64`. The tag stays the same
  while its content changes, so identify a nightly by the version in its asset name, not by the tag.

The launcher's tests read recorded answers of this API in `src-tauri/tests/fixtures/` (`releases-nightly.json` is
the real answer of December 2026); update them when the shape changes.

## Assets of a release

| Asset | What it is |
|---|---|
| `aylo-engine-<version>-<os>-<arch>.zip` | The engine for one platform. `os` is `linux`, `macos` or `windows`; `arch` is `x86_64` or `arm64`. Today the engine ships `linux-x86_64`, `macos-arm64` and `windows-x86_64` |
| `aylo-engine-<version>-<os>-<arch>-symbols.zip` | Debug symbols. A user never needs them: ignore them |
| `launcher-contract-<number>.txt` | Which launchers can install the release (from 0.2.4), see *The contract number* |
| `SHA256SUMS` | One line per zip, `<sha256>  <file name>`, in the format of `sha256sum` |

Pick the zip of the current OS and CPU. If a release has none for this machine, show it as unavailable, with the
reason, instead of hiding it. The CPU is the machine's, not the launcher's build: an Intel build of the launcher that
macOS runs through Rosetta on Apple silicon picks `macos-arm64`.

## Inside the zip

The zip holds one folder with the same name as the zip, without `.zip`:

```
aylo-engine-<version>-<os>-<arch>/
├── runtime/            aylo-runtime(.exe), lib/, plugins/, licenses/   (what a game ships)
├── editor/             aylo-editor(.exe) next to its own copy of the runtime
├── tools/              aylo-sign(.exe), aylo-export(.exe), aylo-init(.exe) (from 0.2.2)
├── templates/          game/ (an empty game), star_catcher/ (the manual's Quickstart game),
│                       atelier/ (the 3D demo, from 0.2.0)
├── manual/             the manual, offline (index.html); may be missing: then link to the online one
├── README.md  LICENSE  VERSION
└── manifest.json
```

- **Extracting.** Keep the Unix permissions, which mark the executables, and keep symbolic links as links: on Linux
  and macOS the zip may contain links between libraries. Never extract a path that leaves the target folder (zip slip).
- **`manifest.json`**:

  ```json
  {
    "name": "aylo-engine",
    "version": "0.1.0-alpha.1",
    "base_version": "0.1.0-alpha.1",
    "commit": "bb098787",
    "platform": "macos",
    "arch": "arm64",
    "toolchain": "clang 22.1.8",
    "library_abi": 2,
    "launcher_contract": 1,
    "files": [{ "path": "runtime/aylo-runtime", "sha256": "..." }]
  }
  ```

  After extracting, check that `name`, `version`, `platform` and `arch` are the expected ones. Check every file of
  `files` against its `sha256`: that proves the install is whole. `version` is the full version (a nightly includes
  its suffix); `base_version` is the one written in the engine's `xmake.lua`.
- **macOS.** The binaries are signed ad hoc. A file downloaded by the launcher's own HTTP client gets no quarantine
  attribute, so Gatekeeper does not block it. Do not add one.

## Running it

| What | Command (working directory: the game folder) |
|---|---|
| Open a game in the editor | `<install>/editor/aylo-editor(.exe) <game folder>` |
| Run the game as a client | `<install>/runtime/aylo-runtime(.exe) <game folder>` |
| Run the game's server | `<install>/runtime/aylo-runtime(.exe) <game folder> --server` |
| Make a new game (from 0.2.2) | `<install>/tools/aylo-init(.exe) --template <template> --output <new folder> -- <name>` |
| Read the version | `<install>/runtime/aylo-runtime(.exe) --version`, whose first line is `aylo-engine <version>` |

- Start them detached: closing the launcher must not stop them. Keep their output in a log file in the launcher's
  logs folder, one file per run, so a crash at start can be shown to the user.
- A client started just after its server waits for it: the two can be started one after the other.
- Ending the process is how a game or a server is stopped, as Ctrl+C in a terminal. Never end the editor that way: it
  may hold unsaved work.
- A non-zero exit within the first seconds means the start failed: show the end of the log.
- Every other `--name value` flag reaches the game's `project.luau` as `engine.args.name`; the launcher passes none in v1.

## A game folder

- A game is a folder that contains `project.luau`; that file is the only one the launcher may require. `scripts/`
  and `assets/` are usual, but a game may have neither.
- Its name, for the list of projects, is the folder name. `project.luau` is Luau code: never parse it.
- A new project is made from a folder of `templates/` of an installed engine (`game/`, `star_catcher/`, `atelier/`), by
  the engine itself: `tools/aylo-init` copies the template and writes the game's name in it, any name. The folder given
  to `--output` must not exist. It ends with `0`, or with `84`, one line on the error output and nothing left behind.
  `--` ends the options, so that a name may start with a dash.
- An engine before 0.2.2 has no `aylo-init`: the new project is then a plain copy of the template's folder, and the
  game keeps the template's title. The copy is the whole game; nothing in it must be renamed.
- Never write into a game folder, except when creating it from a template (D8 of the plan).

## The manual

- Online at `https://ethancharpentier667.github.io/Aylo-Engine/`. Learn links to it and to four of its pages, each a
  folder of the site: `getting-started/`, `quickstart/` (it builds the `star_catcher` template), `engine-calls/` and
  `editor/`. A page that moves only breaks its link; the launcher reads nothing from the site.
- Offline in `manual/index.html` of an install, when the release ships it (see *Inside the zip*).
