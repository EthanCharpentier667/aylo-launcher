import type { ReactNode } from "react";
import { cn } from "@/lib/cn";

export interface EmptyStateProps {
  icon: ReactNode;
  /** What would be here. */
  title: ReactNode;
  /** Why it is empty, in one sentence. */
  description?: ReactNode;
  /** The action that fills it: a primary button, maybe a secondary one. */
  actions?: ReactNode;
  className?: string;
}

/** An empty list or screen: never a dead end, always the action that fills it. */
export function EmptyState({ icon, title, description, actions, className }: EmptyStateProps) {
  return (
    <div
      className={cn(
        "flex flex-col items-center justify-center gap-4 px-8 py-12 text-center",
        className,
      )}
    >
      <div className="flex size-12 items-center justify-center rounded-card border border-border bg-surface text-muted [&_svg]:size-6">
        {icon}
      </div>
      <div className="flex max-w-sm flex-col gap-1">
        <h2 className="text-lg font-semibold text-text">{title}</h2>
        {description && <p className="text-sm text-muted">{description}</p>}
      </div>
      {actions && <div className="flex flex-wrap justify-center gap-2">{actions}</div>}
    </div>
  );
}
