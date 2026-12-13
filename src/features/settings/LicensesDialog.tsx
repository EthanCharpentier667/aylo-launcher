import { useDeferredValue, useEffect, useState } from "react";
import { Banner } from "@/components/ui/Banner";
import { Dialog } from "@/components/ui/Dialog";
import { Input } from "@/components/ui/Field";
import { Skeleton } from "@/components/ui/Skeleton";
import { t } from "@/i18n";
import { getLicenses, type License } from "@/lib/commands";

/** The third-party packages of the app and their licenses, listed when the app was built. */
export function LicensesDialog({ onClose }: { onClose: () => void }) {
  const [licenses, setLicenses] = useState<License[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const deferred = useDeferredValue(query.trim().toLowerCase());

  useEffect(() => {
    let active = true;
    getLicenses().then(
      (list) => {
        if (active) setLicenses(list);
      },
      (e: unknown) => {
        if (active) setError(e instanceof Error ? e.message : String(e));
      },
    );
    return () => {
      active = false;
    };
  }, []);

  const shown = licenses?.filter(
    (l) =>
      !deferred ||
      l.name.toLowerCase().includes(deferred) ||
      l.license.toLowerCase().includes(deferred),
  );

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      title={t("settings.licenses.title")}
      description={
        licenses ? t("settings.licenses.description", { count: licenses.length }) : undefined
      }
      size="lg"
    >
      <div className="flex flex-col gap-3">
        {error && <Banner tone="warning">{error}</Banner>}
        {!error && (
          <Input
            type="search"
            aria-label={t("settings.licenses.search")}
            placeholder={t("settings.licenses.search")}
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
            }}
          />
        )}
        {!licenses && !error && (
          <div className="flex flex-col gap-2">
            <Skeleton className="h-4" />
            <Skeleton className="h-4" />
            <Skeleton className="h-4" />
          </div>
        )}
        {shown && (
          <ul className="flex max-h-80 flex-col overflow-y-auto text-sm">
            {shown.map((l) => (
              <li
                key={`${l.source}:${l.name}@${l.version}`}
                className="flex items-baseline justify-between gap-4 border-b border-border py-1.5 [contain-intrinsic-size:auto_2rem] [content-visibility:auto]"
              >
                <span className="min-w-0 truncate text-text">
                  {l.name} <span className="font-mono text-xs text-muted">{l.version}</span>
                </span>
                <span className="shrink-0 text-xs text-muted">{l.license}</span>
              </li>
            ))}
            {shown.length === 0 && (
              <li className="py-2 text-muted">{t("settings.licenses.none")}</li>
            )}
          </ul>
        )}
      </div>
    </Dialog>
  );
}
