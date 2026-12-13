import { AlertTriangle, CircleAlert, Info, WifiOff } from "lucide-react";
import type { ReactNode } from "react";
import { cn } from "@/lib/cn";

export type BannerTone = "info" | "warning" | "danger" | "offline";

const tones: Record<BannerTone, { className: string; icon: ReactNode }> = {
  info: { className: "border-border bg-surface", icon: <Info className="text-muted" /> },
  offline: { className: "border-border bg-surface", icon: <WifiOff className="text-muted" /> },
  warning: {
    className: "border-transparent bg-warning-soft",
    icon: <AlertTriangle className="text-warning" />,
  },
  danger: {
    className: "border-transparent bg-danger-soft",
    icon: <CircleAlert className="text-danger" />,
  },
};

export interface BannerProps {
  tone?: BannerTone;
  children: ReactNode;
  /** The action that fixes it: Retry, Open logs. */
  action?: ReactNode;
  className?: string;
}

/** A message across the top of a screen about its whole content: offline, an update, a failure to load. */
export function Banner({ tone = "info", children, action, className }: BannerProps) {
  const { className: toneClass, icon } = tones[tone];
  return (
    <div
      role={tone === "danger" ? "alert" : "status"}
      className={cn(
        "flex min-h-10 items-center gap-3 rounded-control border px-3 py-2 text-sm text-text [&>svg]:size-4 [&>svg]:shrink-0",
        toneClass,
        className,
      )}
    >
      <span aria-hidden className="flex [&_svg]:size-4">
        {icon}
      </span>
      <div className="flex-1">{children}</div>
      {action}
    </div>
  );
}
