import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { Button } from "./Button";
import { ConfirmDialog } from "./ConfirmDialog";
import { Dialog } from "./Dialog";
import { TooltipProvider } from "./Tooltip";

function DialogHarness() {
  const [open, setOpen] = useState(false);
  return (
    <TooltipProvider>
      <Button
        onClick={() => {
          setOpen(true);
        }}
      >
        Open
      </Button>
      <Dialog open={open} onOpenChange={setOpen} title="New project" description="Name your game.">
        <input aria-label="Name" />
      </Dialog>
    </TooltipProvider>
  );
}

describe("Dialog", () => {
  it("opens with its title and description, and moves focus inside", async () => {
    const user = userEvent.setup();
    render(<DialogHarness />);

    await user.click(screen.getByRole("button", { name: "Open" }));

    const dialog = screen.getByRole("dialog", { name: "New project" });
    expect(dialog).toHaveAccessibleDescription("Name your game.");
    expect(dialog).toContainElement(document.activeElement as HTMLElement);
  });

  it("closes on Esc and gives the focus back to the button that opened it", async () => {
    const user = userEvent.setup();
    render(<DialogHarness />);
    const opener = screen.getByRole("button", { name: "Open" });

    await user.click(opener);
    await user.keyboard("{Escape}");

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    // Radix gives the focus back once the dialog has unmounted.
    await vi.waitFor(() => {
      expect(opener).toHaveFocus();
    });
  });

  it("closes with the close button", async () => {
    const user = userEvent.setup();
    render(<DialogHarness />);

    await user.click(screen.getByRole("button", { name: "Open" }));
    await user.click(screen.getByRole("button", { name: "Close" }));

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("keeps the focus inside while tabbing", async () => {
    const user = userEvent.setup();
    render(<DialogHarness />);

    await user.click(screen.getByRole("button", { name: "Open" }));
    const dialog = screen.getByRole("dialog");
    for (let i = 0; i < 4; i++) {
      await user.tab();
      expect(dialog).toContainElement(document.activeElement as HTMLElement);
    }
  });
});

describe("ConfirmDialog", () => {
  function renderConfirm(onConfirm: () => Promise<void>, onOpenChange = vi.fn()) {
    render(
      <TooltipProvider>
        <ConfirmDialog
          open
          onOpenChange={onOpenChange}
          title="Remove Pong from the list?"
          description="Your files stay where they are."
          confirmLabel="Remove from list"
          onConfirm={onConfirm}
        />
      </TooltipProvider>,
    );
    return onOpenChange;
  }

  it("focuses Cancel first, so Enter never destroys by accident", () => {
    renderConfirm(() => Promise.resolve());
    expect(screen.getByRole("button", { name: "Cancel" })).toHaveFocus();
  });

  it("runs the action, then closes", async () => {
    const user = userEvent.setup();
    const onConfirm = vi.fn(() => Promise.resolve());
    const onOpenChange = renderConfirm(onConfirm);

    await user.click(screen.getByRole("button", { name: "Remove from list" }));

    expect(onConfirm).toHaveBeenCalledOnce();
    expect(onOpenChange).toHaveBeenCalledWith(false);
  });

  it("cannot be closed while the action runs", async () => {
    const user = userEvent.setup();
    let finish: () => void = () => undefined;
    const onOpenChange = renderConfirm(
      () =>
        new Promise<void>((resolve) => {
          finish = resolve;
        }),
    );

    await user.click(screen.getByRole("button", { name: "Remove from list" }));
    expect(screen.getByRole("button", { name: "Remove from list" })).toHaveAttribute(
      "aria-busy",
      "true",
    );
    await user.keyboard("{Escape}");
    expect(onOpenChange).not.toHaveBeenCalled();

    finish();
    await vi.waitFor(() => {
      expect(onOpenChange).toHaveBeenCalledWith(false);
    });
  });
});
