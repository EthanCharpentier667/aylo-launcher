import { FolderOpen, BookOpen, MoreHorizontal, Star, Trash2 } from "lucide-react";
import { Badge } from "@/components/ui/Badge";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/DropdownMenu";
import { IconButton } from "@/components/ui/IconButton";
import { t } from "@/i18n";
import type { Channel } from "@/lib/catalog";
import { formatBytes } from "@/lib/format";
import type { InstalledEngine } from "@/lib/install";
import { cn } from "@/lib/cn";
import { channelLabel } from "./channel";

export interface InstalledRowProps {
  engine: InstalledEngine;
  channel: Channel;
  isDefault: boolean;
  /** An error of the last action on this row, shown under it. */
  error: string | null;
  onMakeDefault: (version: string) => void;
  onShowInFolder: (engine: InstalledEngine) => void;
  onOpenManual: (version: string) => void;
  onUninstall: (engine: InstalledEngine) => void;
}

/** An installed version: its channel and size, the Default star, and its other actions in the ⋯ menu. */
export function InstalledRow({
  engine,
  channel,
  isDefault,
  error,
  onMakeDefault,
  onShowInFolder,
  onOpenManual,
  onUninstall,
}: InstalledRowProps) {
  const { version } = engine;
  return (
    <li className="flex flex-col gap-1 px-4 py-3">
      <div className="flex items-center gap-3">
        <span
          className="min-w-0 truncate font-mono text-sm whitespace-nowrap text-text"
          title={version}
        >
          {version}
        </span>
        <Badge tone={channel === "stable" ? "success" : "neutral"}>{channelLabel(channel)}</Badge>
        {isDefault && <Badge tone="accent">{t("installs.default")}</Badge>}
        <span className="ml-auto shrink-0 text-xs whitespace-nowrap text-muted tabular-nums">
          {formatBytes(engine.sizeBytes)}
        </span>
        <IconButton
          size="sm"
          label={
            isDefault
              ? t("installs.isDefault", { version })
              : t("installs.makeDefault", { version })
          }
          aria-pressed={isDefault}
          icon={<Star className={cn(isDefault && "fill-accent text-accent")} />}
          onClick={() => {
            if (!isDefault) onMakeDefault(version);
          }}
        />
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <IconButton
              size="sm"
              label={t("installs.more", { version })}
              icon={<MoreHorizontal />}
              noTooltip
            />
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem
              icon={<FolderOpen />}
              onSelect={() => {
                onShowInFolder(engine);
              }}
            >
              {t("installs.showInFolder")}
            </DropdownMenuItem>
            <DropdownMenuItem
              icon={<BookOpen />}
              disabled={!engine.hasManual}
              onSelect={() => {
                onOpenManual(version);
              }}
            >
              {t("installs.openManual")}
            </DropdownMenuItem>
            <DropdownMenuSeparator />
            <DropdownMenuItem
              icon={<Trash2 />}
              tone="danger"
              onSelect={() => {
                onUninstall(engine);
              }}
            >
              {t("installs.uninstall")}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
      {error && (
        <p role="alert" className="text-sm text-danger">
          {error}
        </p>
      )}
    </li>
  );
}
