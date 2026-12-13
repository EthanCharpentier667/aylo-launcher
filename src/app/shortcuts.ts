/**
 * Keyboard shortcuts (docs/design.md). `mod` is Cmd on macOS and Ctrl elsewhere. Shortcuts never fire while the
 * user types in a field, so Cmd+1 in a text box stays the text box's.
 */
export interface Shortcut {
  /** For example `mod+1`, `mod+,`, `mod+n`. */
  keys: string;
  run: () => void;
}

export const isMac =
  typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.userAgent);

/** What a shortcut looks like on this platform: `⌘1` on macOS, `Ctrl+1` elsewhere. */
export function shortcutLabel(keys: string, mac = isMac): string {
  const parts = keys.split("+");
  const key = (parts.at(-1) ?? "").toUpperCase();
  const mods = parts.slice(0, -1).map((mod) => {
    if (mod === "mod") return mac ? "⌘" : "Ctrl";
    if (mod === "shift") return mac ? "⇧" : "Shift";
    if (mod === "alt") return mac ? "⌥" : "Alt";
    return mod;
  });
  return mac ? [...mods, key].join("") : [...mods, key].join("+");
}

/** The same shortcut in the `aria-keyshortcuts` syntax: `Meta+1` or `Control+1`. */
export function ariaShortcut(keys: string, mac = isMac): string {
  return keys
    .split("+")
    .map((part) =>
      part === "mod"
        ? mac
          ? "Meta"
          : "Control"
        : part === "shift"
          ? "Shift"
          : part === "alt"
            ? "Alt"
            : part,
    )
    .join("+");
}

export function matches(event: KeyboardEvent, keys: string, mac = isMac): boolean {
  const parts = keys.toLowerCase().split("+");
  const key = parts.at(-1);
  const wants = new Set(parts.slice(0, -1));
  const mod = mac ? event.metaKey : event.ctrlKey;
  const other = mac ? event.ctrlKey : event.metaKey;
  return (
    event.key.toLowerCase() === key &&
    mod === wants.has("mod") &&
    !other &&
    event.shiftKey === wants.has("shift") &&
    event.altKey === wants.has("alt")
  );
}

/** True when the key press belongs to a text field, a select or editable content. */
export function isTypingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target.isContentEditable) return true;
  if (target instanceof HTMLTextAreaElement || target instanceof HTMLSelectElement) return true;
  if (target instanceof HTMLInputElement) {
    return !["checkbox", "radio", "button", "submit", "reset", "range", "color"].includes(
      target.type,
    );
  }
  return target.getAttribute("role") === "combobox";
}

/** Runs the first shortcut that matches the event; returns whether one did. */
export function handleShortcut(
  event: KeyboardEvent,
  shortcuts: readonly Shortcut[],
  mac = isMac,
): boolean {
  if (event.defaultPrevented || event.repeat || isTypingTarget(event.target)) return false;
  const shortcut = shortcuts.find((s) => matches(event, s.keys, mac));
  if (!shortcut) return false;
  event.preventDefault();
  shortcut.run();
  return true;
}
