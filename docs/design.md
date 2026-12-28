# AYLO Launcher: UX and UI

How the launcher looks and behaves. The visual tokens live in code (LCH-03); this page holds the intent, the screens and
the rules every screen follows. Use the `launcher-ux` skill whenever you build or change a screen.

## Who it is for

A game developer who knows programming, maybe Luau, and never saw AYLO. They opened the launcher to make a game, not
to manage software. Every screen answers "what do I do next?" within a second.

## Principles

1. **One obvious next step.** Each screen has one primary action. *Open* on a project, *Install* on the latest
   version, *Create project* on an empty list.
2. **Never a dead end.** Every empty or error state says what happened and offers the action that fixes it: install an
   engine, locate a moved folder, retry, open the logs.
3. **Fast and calm.** It shows something at once and loads in the background (cached catalog, skeletons, never a
   full-screen spinner). Motion is short (150 to 200 ms), purposeful, and disabled under "reduce motion".
4. **Honest progress.** Downloads show bytes, speed and time left, and can be cancelled. Nothing blocks the rest of
   the app while it runs.
5. **Safe by default.** Destructive actions (uninstall, remove from list) say exactly what they do. *Remove from list*
   never deletes files, and says so.
6. **Keyboard first-class.** Everything is reachable with the keyboard, focus is always visible, and the common
   actions have shortcuts.

## Visual direction

- **Dark theme by default** (game tools live in the dark), with a light theme that follows the system when asked.
- A neutral, slightly cool grey scale for surfaces. **One brand accent** is used for primary actions, selection and
  progress, and nowhere else. Status colours (success, warning, danger) are kept for states.
- **Type**: a clean sans-serif UI face, Inter or the system UI font, in 4 sizes at most, and a monospace face for paths
  and versions.
- **Shape**: 8 px spacing grid, 8 px radius on controls and 12 px on cards, 1 px borders rather than heavy shadows.
- **The memorable thing** is the project card: a generated cover (a gradient seeded by the project's name, with its
  initials) gives every game an identity at a glance. Everything around it stays quiet.
- Contrast meets WCAG AA. Icons come from Lucide, at one stroke width.

### Design system

The tokens are CSS variables in `src/styles.css`, mapped into Tailwind; the components are in `src/components/ui/`.
A screen uses these, never raw colours, sizes or radii.

- **Accent: star gold** (`#f2b63c` in dark, `#e3a223` in light), with dark text on it. It echoes the Quickstart game,
  Star Catcher, and stays rare: primary buttons, selection, progress, focus.
- **Neutrals**: a cool graphite scale (`bg`, `surface`, `raised`, `hover`, `border`, `border-strong`) and three text
  levels (`text`, `muted`, `faint`). Control outlines use `border-strong`, which keeps 3:1 against their surface.
- **Status**: `success`, `warning`, `danger`, each with a `-soft` background for badges and banners.
- **Type**: Inter and JetBrains Mono, bundled with the app (no network). Sizes `xs` 12, `sm` 14 (body), `lg` 18,
  `2xl` 28.
- **Shape and motion**: radii `control` 8 px and `card` 12 px; durations 150 and 200 ms, ease-out; everything stops
  under "reduce motion".
- **Theme**: dark by default; *Light* and *System* can be chosen. The choice is applied before the first paint
  (`public/theme-init.js`), so the window never flashes, and switching does not animate.
- **Project cover**: a gradient of two related hues seeded by the name (case-insensitive), with up to two initials in
  white. Its lightness keeps the initials at 3:1 or more on every hue. A missing folder shows it in greyscale.
- **Gallery**: in a development build, open `#gallery` (or `#gallery/light`) to see every component in its states.

## Layout

```
┌──────────────┬──────────────────────────────────────────────────────┐
│  AYLO        │  Projects                    [Search]  [+ New]  [⋯]│
│              │                                                      │
│ ▸ Projects   │  ┌─────────┐ ┌─────────┐ ┌─────────┐                │
│   Installs   │  │ cover   │ │ cover   │ │ cover   │                │
│   Learn      │  │ Name    │ │ Name    │ │ Name    │                │
│              │  │ 0.1.0 · │ │ 0.1.0 · │ │ ⚠ 0.0.9 │                │
│              │  └─────────┘ └─────────┘ └─────────┘                │
│              │                                                      │
│ ⚙ Settings   │                                                      │
│ v1.0.0  ●    │                     (toasts: bottom right)           │
└──────────────┴──────────────────────────────────────────────────────┘
```

- Window: 1100×720 by default, 880×600 at least; it remembers its size, position and maximised state, and reopens
  on the last screen shown.
- Sidebar: Projects, Installs and Learn; Settings at the bottom with the launcher version. A dot shows that an update
  is ready. A badge on Installs counts the downloads running. The current screen is marked, and each item's tooltip
  gives its shortcut.
- Each screen has its title as the page heading and at most one primary action on the right of it.
- If the settings cannot be read, the launcher opens on Projects with the defaults and a banner says why, with
  *Retry*.
- An unexpected error never leaves a white window: a page says what happened, with *Reload* and *Copy details*.

## Screens

### Projects (home)

- A grid of project cards (cover, name, engine version, last opened), or a compact list. The choice is remembered.
  Sorted by last opened, or by name.
- A card's main action is **Open** (its button, or a double-click on the card), which starts the editor with the
  project's engine. Next to it, **Play** (▶) starts the game without the editor, and becomes
  **Stop** (■) while the game or its server runs. Its `⋯` menu: *Run a player only*, *Run the server only* (*Stop the
  server* while one runs), *Show in folder*, *Change engine version*, *Pin to the
  top*, *Remove from list*. A right-click anywhere on the card opens the same menu at the pointer.
  *Remove from list* asks nothing, since nothing is lost: a toast says the files stay where
  they are.
- *Change engine version* lists the installed versions. Picking one older than the version the project was last opened
  with shows a warning in the dialog: the older one may not read what the newer one saved. It can still be picked.
- States:
  - **Missing engine**: a warning badge and *Install 0.1.0* in place of *Open*.
  - **Missing folder**: the card is greyed and offers *Locate…* or *Remove from list*.
  - **Empty list**: two large actions, *Create a project* and *Add an existing folder*. Dropping a folder on the window
    adds it.
- Search filters by name and path as you type (Cmd/Ctrl+F); Esc clears it.
- *Add folder* opens the system's folder picker, which the Rust side opens (the webview has no dialog permission).
  The grid or list choice and the sort are saved in the settings. Only the Open of a card is a secondary button: with
  many cards, gold everywhere would hide the one primary action of other screens.
- A missing engine offers *Install x.y.z* when the list has that version, otherwise *Choose a version*.
- A failed start opens a dialog wherever you are: what stopped and its exit code, the end of its log, *Copy details*
  and *Show the log*.
- The list lives in the launcher's data (`projects.json`), never in the game folders. A project added from a folder
  takes the folder's name and the default engine; adding a folder already listed shows the existing project. Pinned
  projects come first. A folder without `project.luau` is refused with that reason. *Locate…* accepts only a game
  folder that is not already in the list. A list that cannot be read is moved aside and the launcher starts empty.
- *Play* starts the project's server, unless one already runs, and a game that joins it, so a game is played in one
  click even alone. That server stops when the project's last game closes; one started with *Run the server only* stays.
- *Stop* ends the project's games and its server at once; it is not a failed start. The editor has no Stop, since it may
  hold unsaved work: its badge says *Editor open*, and its window closes it. The launcher only knows what it started
  since it opened: a server left running from before has to be stopped from the system.
- *Open*, *Play* and the *Run* actions start the engine's editor or runtime detached: closing the launcher leaves them running. Each
  run writes its output to `<logs>/<project>-<editor|game|server>-<time>.log`, the last 20 kept per project. A run
  that fails within its first 5 seconds is a failed start: the card shows an error with the last 40 lines of its log
  and *Open the log*. The project's last opened time is updated on each start. A version whose editor or game runs
  cannot be uninstalled.

### New project (dialog)

1. **Template**: cards with a short description, *Empty game* (`templates/game`), *Star Catcher, the Quickstart
   game* (`templates/star_catcher`) and *Atelier*, the 3D demo (`templates/atelier`), when the engine version has it.
2. **Name** and **location**. The location defaults to the projects folder of the settings, and the full path is shown
   live. The name is checked as you type: an empty name, or a folder that already exists, is an error.
3. **Engine version**: the default install. If none is installed, the dialog offers to install the latest one first.
4. **Create**, with *Open in the editor* ticked by default.

Cmd/Ctrl+N opens it from anywhere, as do *New project* in the header of Projects and *Create a project* in its empty
state. The focus starts in Name, so the quickest path is Cmd/Ctrl+N, a name, Enter. Esc closes it without creating
anything, except while the copy runs.

Errors land next to what caused them: a bad or taken name under Name, a location that cannot be written under
Location, a version that is not installed under Engine version, anything else in a banner at the top of the form. With
no engine installed, *Install <latest>* runs the install in the dialog with its progress, then picks that version;
Create stays disabled until then. On success the dialog closes, a toast says *<name> created*, Projects shows the new
card, and the editor starts if *Open in the editor* is ticked.

The templates come from the chosen engine version: the two above first, with their names, then any other the engine
ships, named after its folder. The name becomes the folder name, so it must work on every system: none of
`/ \ : * ? " < > |`, no leading or trailing dot, not a name Windows reserves (`CON`, `NUL`, `COM1`...), at most 100
characters. It is also the game's: the title of its window, and of the editor's (engines before 0.2.2 keep the title of
the template). The project is made in a hidden folder and renamed into place: a failed creation leaves nothing.

### Installs

- **Installed**: a card per version with its version, channel badge, size on disk, a *Default* star, and in the `⋯`
  menu *Show in folder*, *Open the offline manual* and *Uninstall*. Uninstalling a version that projects use names
  them and asks first.
- **Available**: the versions of the enabled channels, newest first, each with *Install*. A version that has no build
  for this OS or CPU is shown disabled, with the reason.
- **An install in progress** is shown in place: a progress bar, then *Verifying…* and *Installing…*, with the speed,
  the time left and *Cancel*. On failure it shows the reason (network, disk full, checksum mismatch) and *Retry*.
  An install works in a hidden folder and moves into place only once every file is checked: a failed or cancelled
  install leaves nothing, and what a crash left behind is cleaned at the next start. Before downloading, the launcher
  checks that the disk has about three times the zip's size free. A version installs once at a time; several versions
  may install side by side.
- **Default**: the first version installed becomes the default; *Uninstall* of the default clears it. A version whose
  editor or game is running, or that is installing, cannot be uninstalled until it stops.
- **Nothing to install**: when every version of the enabled channels is installed and Nightly is off, the list says
  so and offers *Show nightly versions*, which turns the Nightly channel on.
- **Offline**: a banner says the list is from the cache and when it was fetched, with *Retry*.
- **The list** is GitHub's, saved for 10 minutes; *Refresh* asks again. If GitHub limits the launcher, the banner says
  when to try again. Without any saved list, the screen shows the error in place of the list, with *Retry*.
- **Channels**: Stable always; Preview while the engine has no stable release, then when enabled in the settings;
  Nightly when enabled. A version without a `SHA256SUMS` file is shown unavailable: its download could not be checked.
  So is a version packed for a newer launcher (`docs/engine-contract.md`, The contract number), which says to update.

### Learn

- The online manual (`https://ethancharpentier667.github.io/Aylo-Engine/`), with *Open the manual* as the primary
  action, and its key pages: Getting started, Quickstart, Engine calls, The editor. They open in the browser.
- The offline manual of the default install (or the newest one), when it has one: *Open offline*. Without an engine
  it points to Installs; with an engine that has none, it says so.
- *Create from the Quickstart*: the New project dialog on Star Catcher.

### Settings

Sections: **General** (theme, default projects folder), **Engines** (install folder with its size, channels: Preview
and Nightly), **Updates** (check now, install on quit), **Advanced** (open the logs folder, reset the launcher's data),
**About** (version, licenses, links).

Every change applies at once and is saved; there is no Save button. A change that is refused shows its error under
its row.

- **General**: the theme (like the system, light or dark); the projects folder with *Change…* and, when it is not the
  default, *Use the default*; *Show the welcome again*.
- **Engines**: the engines folder with how many versions it holds and their size. Changing it while versions are
  installed asks *Move the installed versions?*: *Move them* moves each version (a rename, or a copy then a delete
  across disks; on a failure the moved ones go back), *Leave them* keeps them in the old folder, where the launcher
  no longer lists them. It is refused while an install or an engine runs. The Preview and Nightly switches.
- **Updates**: where the launcher's update stands (not checked yet, checking, up to date with when, downloading with
  its progress, ready, or why the last check failed) with *Check now*; once an update is downloaded, *Install and
  restart* and its notes. *Install updates when I quit* (on by default) installs a downloaded update as the launcher
  closes. Release builds check at start and every 6 hours, and download an update in the background; the sidebar dot
  shows it is ready. Development builds check only on *Check now*. The updater runs in Rust (D3): an update whose
  signature does not match the launcher's key is refused. Releasing: `docs/release.md`.
- **Advanced**: *Open the logs folder*; *Reset…* asks first, then puts the settings back to their defaults, empties
  the list of projects and the download cache, and shows the welcome. Installed engines, logs and game folders stay on
  disk.
- **About**: the launcher's version, *Third-party licenses* (the npm packages and crates the app ships, listed by
  `scripts/licenses.mjs` before each build, searchable), and links to the manual, the two repositories and a new
  issue.

The settings are saved by the Rust side in `settings.json`, in the app config folder, with a `version` that is
migrated on load. A setting changes only if it is valid (a folder must be a full path the launcher can write to), and
every change is broadcast as `settings-changed`. If the file is unreadable, it is kept as `settings.json.corrupt-<time>`,
the defaults are used, and the log says so. Logs go to `<app data>/logs/`, one file a day, the last 7 kept.

### First run

A three-step welcome, shown once and skippable:

1. Welcome, in one sentence.
2. Install the latest engine, in one click. The download continues in the background.
3. Create a first project (the Star Catcher template is preselected) or add an existing one.

It fills the window, without the sidebar, with the step (*Step 2 of 3*) and *Skip* at the top; the screen shortcuts
are off while it shows, Cmd/Ctrl+N still works. Each step moves the focus to its title. It shows on start while the
settings say the first run is not done; *Skip*, *Create a project* and adding a folder mark it done. *Show the welcome
again* in Settings opens it again.

- **Engine step**: with an engine installed it says which one is ready and offers *Continue*. Otherwise it names the
  latest version and its size with *Install <version>*, which starts the install and moves on at once, and *Not now*.
  Offline, it says an engine needs the internet, with *Retry*, and *Continue* leads to adding a game already on disk.
  With no version for this computer, it says so.
- **Project step**: *Create a project* opens the New project dialog on Star Catcher; *Add a folder* picks a game folder
  and lands on Projects. An install still running shows its progress here, and the dialog waits for it before Create.

From a fresh install: *Get started*, *Install*, *Create a project*, a name, Enter: the editor opens once the engine is
in.

## Feedback

- **Toasts** for results that need no action (installed, project created). They go away after 5 s and pause while
  hovered.
- **Inline errors** in the place where the action was made. A dialog is only used to confirm destructive actions.
- **Error text** says what failed and why, and how to fix it, in plain words. *Copy details* puts the technical part
  in the clipboard for a bug report.

## Speed

- **Cold start under 1.5 s**, from the process start to the first screen painted. The launcher logs it once per run
  ("the first screen shows", in milliseconds). Measured on a release build on an Apple silicon Mac: 0.5 to 0.7 s;
  the very first start of a freshly built binary takes 1.6 s, of which about 1 s is macOS checking the new binary
  before the launcher's code runs.
- **50 projects or more** stay smooth: the grid skips the work for the cards off screen (`content-visibility`), and
  search and sort run on the list in memory, with no request per keystroke.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| Cmd/Ctrl+N | New project |
| Cmd/Ctrl+O | Add an existing folder |
| Cmd/Ctrl+F | Search projects |
| Cmd/Ctrl+1, 2, 3 | Projects, Installs, Learn |
| Cmd/Ctrl+, | Settings |
| Enter | Open the selected project |

`Cmd` is for macOS, `Ctrl` for Linux and Windows. Shortcuts do nothing while you type in a field.
