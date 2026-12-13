import type { ReactNode } from "react";
import { Card } from "@/components/ui/Card";

export function Section({ title, children }: { title: string; children: ReactNode }) {
  const id = `settings-${title.toLowerCase().replace(/\W+/g, "-")}`;
  return (
    <section aria-labelledby={id} className="flex flex-col gap-2">
      <h2 id={id} className="text-sm font-semibold text-text">
        {title}
      </h2>
      <Card className="divide-y divide-border p-0">{children}</Card>
    </section>
  );
}

export function Row({
  label,
  description,
  control,
  error,
}: {
  label: string;
  description?: ReactNode;
  control: ReactNode;
  error?: string | null | undefined;
}) {
  return (
    <div className="flex flex-col gap-2 px-4 py-3">
      <div className="flex items-center justify-between gap-4">
        <div className="flex min-w-0 flex-col gap-0.5">
          <span className="text-sm text-text">{label}</span>
          {description && <div className="min-w-0 text-xs text-muted">{description}</div>}
        </div>
        <div className="flex shrink-0 items-center gap-2">{control}</div>
      </div>
      {error && (
        <p role="alert" className="text-xs text-danger">
          {error}
        </p>
      )}
    </div>
  );
}
