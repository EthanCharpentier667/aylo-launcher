import { mockIPC } from "@tauri-apps/api/mocks";
import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { App } from "./App";

describe("App", () => {
  it("shows the version the backend answers with", async () => {
    mockIPC(() => ({ version: "0.1.0" }));
    render(<App />);

    expect(screen.getByRole("status")).toHaveTextContent("Checking the backend…");
    expect(await screen.findByText("Connected · launcher 0.1.0")).toBeInTheDocument();
  });

  it("shows the error when the backend fails", async () => {
    mockIPC(() => {
      // Tauri rejects with the serialised AppError, a plain object.
      // eslint-disable-next-line @typescript-eslint/only-throw-error
      throw { kind: "internal", message: "No answer." };
    });
    render(<App />);

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "The backend did not answer: No answer.",
    );
  });
});
