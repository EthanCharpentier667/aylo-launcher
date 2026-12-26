<p align="center">
  <img src="docs/brand/launcher.svg" width="144" alt="The launcher's icon: the painted A of AYLO, with an amber bar, on a dark tile">
</p>

# AYLO Launcher

The desktop app to get started with the [AYLO Engine](https://github.com/EthanCharpentier667/Aylo-Engine): install
engine versions, create and open your games, and start the editor, in a few clicks.

![The projects screen: six games as cards, each with its engine version and when it was last opened](docs/screenshots/projects.png)

## Installing

The [download page](https://tanouminou.com/launcher/) offers the file for your system. Or pick it from the latest
[release](https://github.com/EthanCharpentier667/aylo-launcher/releases/latest):

| System | File |
|---|---|
| macOS (Apple silicon) | `AYLO.Launcher_<version>_aarch64.dmg` |
| macOS (Intel) | `AYLO.Launcher_<version>_x64.dmg` |
| Windows (64-bit) | `AYLO.Launcher_<version>_x64-setup.exe` |
| Linux (64-bit) | `AYLO.Launcher_<version>_amd64.AppImage`, or the `.deb` on Debian and Ubuntu |

The launcher then updates itself: it checks for a new version at start and every few hours, and installs it when you
quit, or at once from *Settings > Updates*.

The builds are not signed with an Apple or a Microsoft certificate yet, so the first start asks for a confirmation:

- **macOS**: if it says the app "cannot be opened" or "is damaged", open *System Settings > Privacy & Security* and
  choose *Open Anyway* under the message about AYLO Launcher. Or run
  `xattr -dr com.apple.quarantine "/Applications/AYLO Launcher.app"` once.
- **Windows**: SmartScreen says "Windows protected your PC": choose *More info*, then *Run anyway*.
- **Linux**: make the AppImage executable (`chmod +x`) before starting it.

Updates are signed with the launcher's own key and checked before they install. How releases are made:
[`docs/release.md`](docs/release.md).

## First steps

1. **Start the launcher.** The welcome installs the latest engine for you, in a few clicks. You can skip it and come
   back to it from *Settings*.
2. **Create a game.** *New project* (Ctrl+N, or Cmd+N on macOS): pick a template, *Empty game* or the *Star Catcher*
   game of the manual's Quickstart, give it a name, and *Create*. The editor opens on it.
3. **Open it again later** from *Projects*: *Open* starts the editor, and the `⋯` menu has *Run game*, *Show in
   folder* and *Change engine version*. *Add folder* adds a game you already have.
4. **Manage engine versions** in *Installs*: install, uninstall, and choose the default for new games. Preview and
   nightly builds appear once you turn their channel on in *Settings*.
5. **Learn** opens the engine's manual, online, or offline from the installed engine.

![The installs screen: the installed engine version, marked as the default](docs/screenshots/installs.png)

Your games stay yours: the launcher writes into a game folder only when it creates it, and *Remove from list* only
forgets a game, it never deletes its folder.

## Known limits

- The builds are not signed by Apple or Microsoft yet (see above).
- Windows and Linux builds are 64-bit Intel and AMD (x86_64) only.
- The interface is in English only.
- The AYLO Engine itself is in alpha: its versions, and what the launcher can do with them, change quickly.

Found a bug? [Open an issue](https://github.com/EthanCharpentier667/aylo-launcher/issues/new/choose) with your system,
the launcher version (at the bottom of the sidebar) and the steps. *Settings > Advanced > Open the logs folder* shows
the logs.

## Develop

Needs Node 24.15 or later (`.nvmrc`), pnpm, Rust (`rust-toolchain.toml`) and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) of your OS.

```sh
pnpm install
pnpm tauri dev
```

The checks are listed in [`AGENTS.md`](AGENTS.md#commands).

## Docs

- [`docs/plan.md`](docs/plan.md): decisions, scope, tasks.
- [`docs/design.md`](docs/design.md): screens and UX rules.
- [`docs/engine-contract.md`](docs/engine-contract.md): what the launcher relies on from the engine.
- [`AGENTS.md`](AGENTS.md): how to work in this repository, for people and agents.

## Stack

Tauri 2 (Rust) · React 19 · TypeScript · Vite · Tailwind CSS 4 · Radix UI.
