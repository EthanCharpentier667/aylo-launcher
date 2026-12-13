import { useState } from "react";
import { useAppStatus } from "@/app/status-context";
import { Button } from "@/components/ui/Button";
import { Progress } from "@/components/ui/Progress";
import { Switch } from "@/components/ui/Switch";
import { t } from "@/i18n";
import { formatBytes, formatRelative } from "@/lib/format";
import type { Settings } from "@/lib/settings";
import { checkForUpdate, installUpdate } from "@/lib/updater";
import { Row, Section } from "./rows";

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export interface UpdatesSectionProps {
  installOnQuit: boolean;
  onInstallOnQuitChange: (on: boolean) => Promise<Settings>;
}

/** The launcher's own updates: where they stand, Check now, Install and restart, and install on quit. */
export function UpdatesSection({ installOnQuit, onInstallOnQuitChange }: UpdatesSectionProps) {
  const { update } = useAppStatus();
  const [installing, setInstalling] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const check = () => {
    setError(null);
    checkForUpdate().catch((e: unknown) => {
      setError(messageOf(e));
    });
  };

  const install = () => {
    setError(null);
    setInstalling(true);
    // On success the launcher restarts and this never resolves.
    installUpdate().catch((e: unknown) => {
      setInstalling(false);
      setError(messageOf(e));
    });
  };

  let description;
  switch (update.state) {
    case "idle":
      description = t("updates.idle");
      break;
    case "checking":
      description = t("updates.checking");
      break;
    case "upToDate":
      description = t("updates.upToDate", { when: formatRelative(update.checkedAt) });
      break;
    case "downloading":
      description = (
        <Progress
          className="mt-1"
          label={t("updates.downloading", { version: update.version })}
          value={update.total ? (update.received / update.total) * 100 : null}
          detail={formatBytes(update.received)}
        />
      );
      break;
    case "ready":
      description = t("updates.ready", { version: update.version });
      break;
    case "failed":
      description = (
        <span className="text-danger">
          {t("updates.failed", {
            message: update.error.message,
            when: formatRelative(update.checkedAt),
          })}
        </span>
      );
      break;
  }

  const busy = update.state === "checking" || update.state === "downloading";

  return (
    <Section title={t("settings.updates")}>
      <Row
        label={t("updates.title")}
        description={description}
        control={
          update.state === "ready" ? (
            <Button variant="primary" size="sm" loading={installing} onClick={install}>
              {t("updates.install")}
            </Button>
          ) : (
            <Button size="sm" loading={update.state === "checking"} disabled={busy} onClick={check}>
              {t("updates.check")}
            </Button>
          )
        }
        error={error}
      />
      {update.state === "ready" && update.notes && (
        <div className="px-4 py-3">
          <h3 className="mb-1 text-xs font-medium text-muted">{t("updates.notes")}</h3>
          <p className="max-h-40 overflow-y-auto text-sm whitespace-pre-line text-text">
            {update.notes}
          </p>
        </div>
      )}
      <div className="px-4 py-3">
        <Switch
          checked={installOnQuit}
          onCheckedChange={(on) => {
            setError(null);
            onInstallOnQuitChange(on).catch((e: unknown) => {
              setError(messageOf(e));
            });
          }}
          label={t("updates.onQuit")}
          description={t("updates.onQuit.description")}
        />
      </div>
    </Section>
  );
}
