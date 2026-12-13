import { useState } from "react";
import { Banner } from "@/components/ui/Banner";
import { Button } from "@/components/ui/Button";
import { Dialog } from "@/components/ui/Dialog";
import { t } from "@/i18n";
import { formatBytes } from "@/lib/format";
import { setEnginesDir } from "@/lib/settings";

export interface EnginesFolderDialogProps {
  /** The folder in use. */
  from: string;
  /** The new folder; `null` for the default. */
  to: string | null;
  count: number;
  size: number;
  onClose: () => void;
}

/** Asks whether the installed versions move with the engines folder, then changes it. */
export function EnginesFolderDialog({ from, to, count, size, onClose }: EnginesFolderDialogProps) {
  const [busy, setBusy] = useState<"move" | "leave" | null>(null);
  const [error, setError] = useState<string | null>(null);

  const change = (move: boolean) => {
    setBusy(move ? "move" : "leave");
    setError(null);
    setEnginesDir(to, move).then(onClose, (e: unknown) => {
      setBusy(null);
      setError(e instanceof Error ? e.message : String(e));
    });
  };

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      title={t("settings.enginesMove.title")}
      description={t("settings.enginesMove.description", {
        count,
        size: formatBytes(size),
        from,
        to: to ?? t("settings.enginesMove.default"),
      })}
      dismissible={busy === null}
      footer={
        <>
          <Button variant="ghost" disabled={busy !== null} onClick={onClose}>
            {t("ui.cancel")}
          </Button>
          <Button
            loading={busy === "leave"}
            disabled={busy === "move"}
            onClick={() => {
              change(false);
            }}
          >
            {t("settings.enginesMove.leave")}
          </Button>
          <Button
            variant="primary"
            loading={busy === "move"}
            disabled={busy === "leave"}
            onClick={() => {
              change(true);
            }}
          >
            {t("settings.enginesMove.move")}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-3 text-sm text-muted">
        <p>{t("settings.enginesMove.leaveHint")}</p>
        {error && <Banner tone="danger">{error}</Banner>}
      </div>
    </Dialog>
  );
}
