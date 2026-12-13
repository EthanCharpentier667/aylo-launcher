import { Download } from "lucide-react";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { t } from "@/i18n";
import type { EngineRelease } from "@/lib/catalog";
import { formatBytes, formatDate } from "@/lib/format";
import type { InstallJob } from "@/lib/install-jobs";
import { channelLabel } from "./channel";
import { JobStatus } from "./JobStatus";

export interface AvailableRowProps {
  release: EngineRelease;
  job: InstallJob | undefined;
  /** The one primary action of the screen: the newest version that can be installed. */
  primary: boolean;
  onInstall: (version: string) => void;
}

/** A version that can be installed, its install in progress, or the reason it cannot be installed here. */
export function AvailableRow({ release, job, primary, onInstall }: AvailableRowProps) {
  const { version, asset } = release;
  return (
    <li className="flex flex-col gap-2 px-4 py-3">
      <div className="flex items-center gap-3">
        <span
          className="min-w-0 truncate font-mono text-sm whitespace-nowrap text-text"
          title={version}
        >
          {version}
        </span>
        <Badge tone={release.channel === "stable" ? "success" : "neutral"}>
          {channelLabel(release.channel)}
        </Badge>
        <span className="ml-auto flex shrink-0 items-center gap-3 text-xs whitespace-nowrap text-muted tabular-nums">
          {release.publishedAt && (
            <span className="hidden lg:inline">
              {t("installs.published", { date: formatDate(release.publishedAt) })}
            </span>
          )}
          {asset && <span>{formatBytes(asset.size)}</span>}
        </span>
        {!job && (
          <Button
            size="sm"
            variant={primary ? "primary" : "secondary"}
            icon={<Download />}
            disabled={!asset}
            aria-label={t("installs.install", { version })}
            onClick={() => {
              onInstall(version);
            }}
          >
            {t("installs.installShort")}
          </Button>
        )}
      </div>
      {!asset && release.unavailable && <p className="text-xs text-muted">{release.unavailable}</p>}
      {job && <JobStatus version={version} job={job} onRetry={onInstall} />}
    </li>
  );
}
