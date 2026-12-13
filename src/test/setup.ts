import "@testing-library/jest-dom/vitest";
import { clearMocks } from "@tauri-apps/api/mocks";
import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";

afterEach(async () => {
  cleanup();
  // Unmounting stops event listeners asynchronously: let them finish before the Tauri mocks go away.
  await new Promise((resolve) => setTimeout(resolve, 0));
  clearMocks();
});
