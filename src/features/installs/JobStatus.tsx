import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { Progress } from "@/components/ui/Progress";
import { t } from "@/i18n";
import { formatBytes, secondsLeft } from "@/lib/format";
import { dismissInstall, stopInstall, type InstallJob } from "@/lib/install-jobs";

function timeLeft(seconds: number | null): string | null {
  if (seconds === null) return null;
  return seconds < 90
    ? t("installs.progress.seconds", { seconds })
    : t("installs.progress.minutes", { minutes: Math.round(seconds / 60) });
}

function describe(version: string, job: Exclude<InstallJob, { phase: "failed" }>) {
  switch (job.phase) {
    case "starting":
      return { label: t("installs.phase.starting", { version }), value: null, detail: null };
    case "downloading": {
      const parts = [
        t("installs.progress.bytes", {
          received: formatBytes(job.received),
          total: formatBytes(job.total),
        }),
      ];
      if (job.bytesPerSecond > 0) {
        parts.push(t("installs.progress.speed", { speed: formatBytes(job.bytesPerSecond) }));
      }
      const left = timeLeft(secondsLeft(job.total - job.received, job.bytesPerSecond));
      if (left) parts.push(left);
      return {
        label: t("installs.phase.downloading", { version }),
        value: job.total > 0 ? (job.received / job.total) * 100 : null,
        detail: parts.join(", "),
      };
    }
    case "verifying":
      return { label: t("installs.phase.verifying", { version }), value: null, detail: null };
    case "extracting":
    case "checking":
      return {
        label: t(`installs.phase.${job.phase}`, { version }),
        value: job.total > 0 ? (job.done / job.total) * 100 : null,
        detail: t("installs.progress.files", { done: job.done, total: job.total }),
      };
  }
}

export interface JobStatusProps {
  version: string;
  job: InstallJob;
  /** Starts the install again after a failure. */
  onRetry: (version: string) => void;
}

/** An install in place of its row's actions: its progress and Cancel, or its failure with Retry. */
export function JobStatus({ version, job, onRetry }: JobStatusProps) {
  const [cancelling, setCancelling] = useState(false);

  if (job.phase === "failed") {
    return (
      <div className="flex items-center gap-3">
        <p role="alert" className="min-w-0 flex-1 text-sm text-danger">
          {t("installs.failed", { version, message: job.error.message })}
        </p>
        <Button
          variant="ghost"
          size="sm"
          onClick={() => {
            dismissInstall(version);
          }}
        >
          {t("installs.dismiss")}
        </Button>
        <Button
          size="sm"
          onClick={() => {
            onRetry(version);
          }}
        >
          {t("installs.retry")}
        </Button>
      </div>
    );
  }

  const { label, value, detail } = describe(version, job);
  return (
    <div className="flex items-center gap-4">
      <Progress className="min-w-0 flex-1" label={label} value={value} detail={detail} />
      <Button
        variant="ghost"
        size="sm"
        loading={cancelling}
        disabled={job.phase === "starting"}
        onClick={() => {
          setCancelling(true);
          stopInstall(version).catch(() => {
            // The install ended on its own meanwhile; its own result is shown.
            setCancelling(false);
          });
        }}
      >
        {cancelling ? t("installs.cancelling") : t("installs.cancel")}
      </Button>
    </div>
  );
}
