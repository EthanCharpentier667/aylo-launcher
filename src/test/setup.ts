import "@testing-library/jest-dom/vitest";
import { clearMocks } from "@tauri-apps/api/mocks";
import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";

// jsdom has no ResizeObserver; Radix measures some controls (the checkbox) with it.
class NoResizeObserver {
  observe = () => undefined;
  unobserve = () => undefined;
  disconnect = () => undefined;
}
Object.defineProperty(globalThis, "ResizeObserver", { value: NoResizeObserver, writable: true });

afterEach(async () => {
  cleanup();
  // Unmounting stops event listeners asynchronously: let them finish before the Tauri mocks go away.
  await new Promise((resolve) => setTimeout(resolve, 0));
  clearMocks();
});

// jsdom lays nothing out: Radix's select scrolls to the picked option when it opens.
Element.prototype.scrollIntoView = () => undefined;
