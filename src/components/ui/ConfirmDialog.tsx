import { useRef, useState, type ReactNode } from "react";
import { t } from "@/i18n";
import { Button } from "./Button";
import { Dialog } from "./Dialog";

export interface ConfirmDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: ReactNode;
  /** What the action does and does not do: "Removes the project from this list. Your files stay where they are." */
  description: ReactNode;
  /** A verb: "Uninstall 0.1.0", never "OK". */
  confirmLabel: string;
  /** Runs the action. While its promise runs, the dialog shows it and cannot be closed. */
  onConfirm: () => void | Promise<void>;
  tone?: "danger" | "primary";
  children?: ReactNode;
}

/** Asks before an action that loses something. Cancel has the focus, so Enter never destroys by accident. */
export function ConfirmDialog({
  open,
  onOpenChange,
  title,
  description,
  confirmLabel,
  onConfirm,
  tone = "danger",
  children,
}: ConfirmDialogProps) {
  const [busy, setBusy] = useState(false);
  const cancelRef = useRef<HTMLButtonElement>(null);

  const confirm = async () => {
    setBusy(true);
    try {
      await onConfirm();
      onOpenChange(false);
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      title={title}
      description={description}
      size="sm"
      dismissible={!busy}
      initialFocus={cancelRef}
      footer={
        <>
          <Button
            variant="ghost"
            disabled={busy}
            ref={cancelRef}
            onClick={() => {
              onOpenChange(false);
            }}
          >
            {t("ui.cancel")}
          </Button>
          <Button
            variant={tone}
            loading={busy}
            onClick={() => {
              void confirm();
            }}
          >
            {confirmLabel}
          </Button>
        </>
      }
    >
      {children}
    </Dialog>
  );
}
