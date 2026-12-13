import { describe, expect, it, vi } from "vitest";
import { ariaShortcut, handleShortcut, isTypingTarget, matches, shortcutLabel } from "./shortcuts";

function key(init: KeyboardEventInit & { key: string }, target?: EventTarget) {
  const event = new KeyboardEvent("keydown", { bubbles: true, cancelable: true, ...init });
  if (target) Object.defineProperty(event, "target", { value: target });
  return event;
}

describe("matches", () => {
  it("uses Cmd on macOS and Ctrl elsewhere", () => {
    expect(matches(key({ key: "1", metaKey: true }), "mod+1", true)).toBe(true);
    expect(matches(key({ key: "1", ctrlKey: true }), "mod+1", true)).toBe(false);
    expect(matches(key({ key: "1", ctrlKey: true }), "mod+1", false)).toBe(true);
    expect(matches(key({ key: "1", metaKey: true }), "mod+1", false)).toBe(false);
  });

  it("needs the exact modifiers", () => {
    expect(matches(key({ key: "1" }), "mod+1", true)).toBe(false);
    expect(matches(key({ key: "1", metaKey: true, shiftKey: true }), "mod+1", true)).toBe(false);
    expect(matches(key({ key: ",", metaKey: true }), "mod+,", true)).toBe(true);
    expect(matches(key({ key: "N", metaKey: true }), "mod+n", true)).toBe(true);
  });
});

describe("isTypingTarget", () => {
  it("is true for text fields and editable content", () => {
    const text = document.createElement("input");
    const box = document.createElement("input");
    box.type = "checkbox";
    const editable = document.createElement("div");
    editable.contentEditable = "true";
    Object.defineProperty(editable, "isContentEditable", { value: true });

    expect(isTypingTarget(text)).toBe(true);
    expect(isTypingTarget(document.createElement("textarea"))).toBe(true);
    expect(isTypingTarget(editable)).toBe(true);
    expect(isTypingTarget(box)).toBe(false);
    expect(isTypingTarget(document.createElement("button"))).toBe(false);
    expect(isTypingTarget(null)).toBe(false);
  });
});

describe("handleShortcut", () => {
  it("runs the matching shortcut and stops the browser's default", () => {
    const run = vi.fn();
    const event = key({ key: "2", metaKey: true }, document.body);

    expect(handleShortcut(event, [{ keys: "mod+2", run }], true)).toBe(true);
    expect(run).toHaveBeenCalledOnce();
    expect(event.defaultPrevented).toBe(true);
  });

  it("does nothing while typing in a field", () => {
    const run = vi.fn();
    const event = key({ key: "2", metaKey: true }, document.createElement("input"));

    expect(handleShortcut(event, [{ keys: "mod+2", run }], true)).toBe(false);
    expect(run).not.toHaveBeenCalled();
  });

  it("ignores held keys", () => {
    const run = vi.fn();
    handleShortcut(
      key({ key: "2", metaKey: true, repeat: true }, document.body),
      [{ keys: "mod+2", run }],
      true,
    );
    expect(run).not.toHaveBeenCalled();
  });
});

describe("labels", () => {
  it("shows the platform's keys", () => {
    expect(shortcutLabel("mod+1", true)).toBe("⌘1");
    expect(shortcutLabel("mod+1", false)).toBe("Ctrl+1");
    expect(shortcutLabel("mod+,", false)).toBe("Ctrl+,");
    expect(ariaShortcut("mod+1", true)).toBe("Meta+1");
    expect(ariaShortcut("mod+1", false)).toBe("Control+1");
  });
});
