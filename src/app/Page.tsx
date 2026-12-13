import type { ReactNode } from "react";

export interface PageProps {
  title: string;
  description?: ReactNode;
  /** The page's actions, on the right of the title; one primary at most. */
  actions?: ReactNode;
  children?: ReactNode;
}

/** The frame of a screen: its title as the page's heading, its actions, and its content that scrolls. */
export function Page({ title, description, actions, children }: PageProps) {
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <header className="flex h-14 shrink-0 items-center justify-between gap-4 px-6">
        <h1 className="text-lg font-semibold">{title}</h1>
        {actions && <div className="flex items-center gap-2">{actions}</div>}
      </header>
      <div className="min-h-0 flex-1 overflow-y-auto px-6 pb-6">
        {description && <p className="text-muted">{description}</p>}
        {children}
      </div>
    </div>
  );
}
