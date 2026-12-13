import { useEffect, useState } from "react";
import { Button } from "@/components/ui/Button";
import { Dialog } from "@/components/ui/Dialog";
import { t } from "@/i18n";
import { onRunEnded, revealInFolder, type RunEnded } from "@/lib/launch";
import { listProjects } from "@/lib/projects";

/**
 * Shows a dialog when an editor or a game fails within its first seconds, wherever the user is: what stopped, the
 * end of its log, Copy details and Show the log.
 */
export function FailedStarts() {
  const [failure, setFailure] = useState<{ ended: RunEnded; name: string } | null>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    const unlisten = onRunEnded((ended) => {
      if (!ended.failedStart) return;
      listProjects().then(
        (projects) => {
          const name = projects.find((p) => p.id === ended.projectId)?.name ?? ended.projectId;
          setCopied(false);
          setFailure({ ended, name });
        },
        () => {
          setFailure({ ended, name: ended.projectId });
        },
      );
    });
    return () => {
      void unlisten.then((stop) => {
        stop();
      });
    };
  }, []);

  if (!failure) return null;
  const { ended, name } = failure;
  const code = ended.code ?? t("projects.failed.signal");
  const summary = t(`projects.failed.${ended.kind}`, { code });
  const close = () => {
    setFailure(null);
  };

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open) close();
      }}
      title={t("projects.failed.title", { name })}
      description={summary}
      size="lg"
      footer={
        <>
          <Button
            variant="ghost"
            onClick={() => {
              void navigator.clipboard
                .writeText(`${summary}\n${ended.log}\n\n${ended.logTail}`)
                .then(() => {
                  setCopied(true);
                });
            }}
          >
            {copied ? t("projects.failed.copied") : t("projects.failed.copy")}
          </Button>
          <Button
            onClick={() => {
              void revealInFolder(ended.log).catch(() => undefined);
            }}
          >
            {t("projects.failed.openLog")}
          </Button>
          <Button variant="primary" onClick={close}>
            {t("projects.failed.close")}
          </Button>
        </>
      }
    >
      <p className="mb-2 text-xs font-medium text-muted">{t("projects.failed.log")}</p>
      <pre className="max-h-72 overflow-auto rounded-control border border-border bg-bg p-3 font-mono text-xs whitespace-pre-wrap text-text">
        {ended.logTail || t("projects.failed.empty")}
      </pre>
    </Dialog>
  );
}
