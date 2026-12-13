import { Progress as ProgressPrimitive } from "radix-ui";
import type { ReactNode } from "react";
import { t } from "@/i18n";
import { cn } from "@/lib/cn";

export interface ProgressProps {
  /** 0 to 100, or `null` while the total is unknown. */
  value: number | null;
  /** What is in progress: "Downloading 0.1.0". */
  label: ReactNode;
  /** Details on the right: bytes, speed, time left. Defaults to the percentage. */
  detail?: ReactNode;
  tone?: "accent" | "danger";
  className?: string;
}

/** A progress bar with its label. Honest: it shows what is known, and moves only when the work does. */
export function Progress({ value, label, detail, tone = "accent", className }: ProgressProps) {
  const percent = value === null ? null : Math.round(Math.min(100, Math.max(0, value)));
  return (
    <div className={cn("flex flex-col gap-1.5", className)}>
      <div className="flex items-baseline justify-between gap-4 text-xs">
        <span className="text-text">{label}</span>
        <span className="font-mono text-muted tabular-nums">
          {detail ?? (percent === null ? null : t("ui.progress.percent", { percent }))}
        </span>
      </div>
      <ProgressPrimitive.Root
        value={percent}
        max={100}
        aria-label={typeof label === "string" ? label : undefined}
        className="relative h-1.5 overflow-hidden rounded-full bg-hover"
      >
        <ProgressPrimitive.Indicator
          className={cn(
            "h-full rounded-full transition-[width] duration-200 ease-out",
            tone === "danger" ? "bg-danger" : "bg-accent",
            percent === null && "w-1/3 animate-[indeterminate_1.2s_ease-in-out_infinite]",
          )}
          style={percent === null ? undefined : { width: `${percent}%` }}
        />
      </ProgressPrimitive.Root>
    </div>
  );
}
