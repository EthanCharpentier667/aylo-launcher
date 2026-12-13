import { CheckCircle2, CircleAlert, Info, X } from "lucide-react";
import { Toast as ToastPrimitive } from "radix-ui";
import { useCallback, useMemo, useRef, useState, type ReactNode } from "react";
import { t } from "@/i18n";
import { cn } from "@/lib/cn";
import {
  TOAST_DURATION_MS,
  ToastContext,
  type ToastOptions,
  type ToastTone,
} from "./toast-context";

interface ToastItem extends ToastOptions {
  id: number;
  open: boolean;
}

const icons: Record<ToastTone, ReactNode> = {
  info: <Info aria-hidden className="text-muted" />,
  success: <CheckCircle2 aria-hidden className="text-success" />,
  danger: <CircleAlert aria-hidden className="text-danger" />,
};

/** Holds the queue of toasts and shows them at the bottom right, newest last. */
export function ToastProvider({ children }: { children: ReactNode }) {
  const [items, setItems] = useState<ToastItem[]>([]);
  const nextId = useRef(1);

  const toast = useCallback((options: ToastOptions) => {
    const id = nextId.current++;
    // Three at most on screen: the oldest one goes first.
    setItems((current) => [
      ...current.filter((item) => item.open).slice(-2),
      { ...options, id, open: true },
    ]);
  }, []);

  const close = useCallback((id: number) => {
    setItems((current) =>
      current.map((item) => (item.id === id ? { ...item, open: false } : item)),
    );
  }, []);

  const value = useMemo(() => ({ toast }), [toast]);

  return (
    <ToastContext value={value}>
      <ToastPrimitive.Provider duration={TOAST_DURATION_MS} label={t("ui.notifications")}>
        {children}
        {items.map((item) => (
          <ToastPrimitive.Root
            key={item.id}
            open={item.open}
            onOpenChange={(open) => {
              if (!open) close(item.id);
            }}
            className={cn(
              "flex w-80 animate-slide-in items-start gap-3 rounded-card border border-border bg-raised p-3 shadow-pop",
              "data-[state=closed]:hidden [&_svg]:size-4 [&_svg]:shrink-0",
            )}
          >
            <span className="mt-0.5">{icons[item.tone ?? "info"]}</span>
            <div className="flex flex-1 flex-col gap-0.5">
              <ToastPrimitive.Title className="text-sm font-medium text-text">
                {item.title}
              </ToastPrimitive.Title>
              {item.description && (
                <ToastPrimitive.Description className="text-xs text-muted">
                  {item.description}
                </ToastPrimitive.Description>
              )}
            </div>
            <ToastPrimitive.Close
              aria-label={t("ui.dismiss")}
              className="-m-1 flex size-6 items-center justify-center rounded-control text-muted hover:bg-hover hover:text-text"
            >
              <X aria-hidden strokeWidth={2} />
            </ToastPrimitive.Close>
          </ToastPrimitive.Root>
        ))}
        <ToastPrimitive.Viewport className="fixed right-4 bottom-4 z-50 flex flex-col gap-2 outline-none" />
      </ToastPrimitive.Provider>
    </ToastContext>
  );
}
