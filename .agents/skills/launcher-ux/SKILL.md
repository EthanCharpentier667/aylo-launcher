---
name: launcher-ux
description: How to build or change a screen, dialog, component or style of the AYLO Launcher so it stays beautiful, consistent and practical - the design system, the states every screen must cover, accessibility, copy and the review before calling it done. Use for any frontend work under src/ (features, components/ui, styles), for "make it look better", "add a screen", "UX", "UI", or a design review.
---

# Launcher UX and UI

The launcher must be **minimal, beautiful and practical**. `docs/design.md` is the specification: its principles, the
visual direction, the layout, each screen and its states, the shortcuts. Read it before you change a screen. If what
you build is not there, add it there in the same pull request.

## Before you build

1. Read the screen's section in `docs/design.md`, and the task's acceptance criteria.
2. Invoke `frontend-design` for the visual work, with this brief: a desktop tool for game developers, dark-first,
   calm surfaces, one brand accent, and the project cover as the one bold element. It works inside the tokens of
   `src/components/ui/`; it never brings its own colours, fonts or radii.
3. Reuse the design system (`src/components/ui/`) before you write a new component. A new pattern that more than one
   screen will use goes in the design system, with its states.

## Every screen covers every state

Build and look at each one; none is "later":

| State | What it shows |
|---|---|
| Loading | Skeletons in the shape of the content, never a full-screen spinner; cached data first if there is some |
| Empty | What would be here, and the action that fills it |
| Error | What failed, why, and the action that fixes it (Retry, Locate, Open logs), plus *Copy details* |
| Offline | The cached content, with a banner saying when it was fetched and *Retry* |
| Busy | The action in progress in place (progress, Cancel); the rest of the app stays usable |
| Plenty | 50 projects or 30 versions: it scrolls, searches and stays fast |

## Rules

- **One primary action per view**, in the accent colour. Other actions are secondary or tucked into a `⋯` menu.
- **Copy**: short sentences in the second person, verbs on buttons (*Install 0.1.0*, *Create project*, not *OK*),
  no jargon (*engine version*, not *runtime build*). Every string goes through `src/i18n/`.
- **Destructive actions** say exactly what they do and do not do ("Removes the project from this list. Your files
  stay where they are."), and confirm only when something is really lost.
- **Keyboard**: everything is reachable with Tab and arrows, Esc closes, Enter confirms, the shortcuts of
  `docs/design.md` work, and the focus ring is always visible.
- **Accessibility**: Radix primitives for dialogs, menus, tooltips, tabs and selects. Labels on icon buttons, AA
  contrast in both themes, `prefers-reduced-motion` respected, text that still fits at 125% zoom.
- **Motion**: 150 to 200 ms with ease-out, used only to explain a change (a card appearing, a panel opening).
- **Performance**: no layout shift when data arrives, virtualise long lists, and no request on every keystroke.

## Review before done

Run the app (`pnpm tauri dev`) and check, then write in the pull request what you checked:

- every state of the table above, in the dark and the light theme;
- the screen used with the keyboard only;
- the window at its smallest size (880×600) and maximised;
- a screenshot of each new or changed screen in the pull request.
