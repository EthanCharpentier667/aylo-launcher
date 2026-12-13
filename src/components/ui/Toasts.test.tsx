import { useEffect } from "react";
import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { TOAST_DURATION_MS, useToast, type ToastOptions } from "./toast-context";
import { ToastProvider } from "./Toasts";

const api: { show: (options: ToastOptions) => void } = { show: () => undefined };

function Capture() {
  const { toast } = useToast();
  useEffect(() => {
    api.show = toast;
  }, [toast]);
  return null;
}

function renderToasts() {
  render(
    <ToastProvider>
      <Capture />
    </ToastProvider>,
  );
}

describe("Toasts", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("shows a toast with its title and description", () => {
    renderToasts();
    act(() => {
      api.show({ title: "0.1.0 installed", description: "Ready to use.", tone: "success" });
    });

    expect(screen.getByText("0.1.0 installed")).toBeInTheDocument();
    expect(screen.getByText("Ready to use.")).toBeInTheDocument();
  });

  it("goes away after 5 seconds", () => {
    renderToasts();
    act(() => {
      api.show({ title: "Project created" });
    });

    act(() => {
      vi.advanceTimersByTime(TOAST_DURATION_MS - 100);
    });
    expect(screen.getByText("Project created")).toBeVisible();

    act(() => {
      vi.advanceTimersByTime(200);
    });
    expect(screen.queryByText("Project created")).not.toBeInTheDocument();
  });

  it("pauses while hovered, and resumes after", () => {
    renderToasts();
    act(() => {
      api.show({ title: "Project created" });
    });
    const viewport = screen.getByRole("region");

    fireEvent.pointerMove(viewport);
    act(() => {
      vi.advanceTimersByTime(TOAST_DURATION_MS * 2);
    });
    expect(screen.getByText("Project created")).toBeInTheDocument();

    fireEvent.pointerLeave(viewport);
    act(() => {
      vi.advanceTimersByTime(TOAST_DURATION_MS + 100);
    });
    expect(screen.queryByText("Project created")).not.toBeInTheDocument();
  });

  it("closes with the dismiss button", () => {
    renderToasts();
    act(() => {
      api.show({ title: "Project created" });
    });

    fireEvent.click(screen.getByRole("button", { name: "Dismiss" }));

    expect(screen.queryByText("Project created")).not.toBeInTheDocument();
  });

  it("keeps three toasts at most, dropping the oldest", () => {
    renderToasts();
    act(() => {
      for (const title of ["One", "Two", "Three", "Four"]) api.show({ title });
    });

    expect(screen.queryByText("One")).not.toBeInTheDocument();
    expect(screen.getByText("Two")).toBeInTheDocument();
    expect(screen.getByText("Four")).toBeInTheDocument();
  });
});
