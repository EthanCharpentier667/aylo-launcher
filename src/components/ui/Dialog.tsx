import { X } from "lucide-react";
import { Dialog as DialogPrimitive } from "radix-ui";
import { useRef, type ReactNode, type RefObject } from "react";
import { t } from "@/i18n";
import { cn } from "@/lib/cn";
import { IconButton } from "./IconButton";

export interface DialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: ReactNode;
  /** One sentence under the title; also read by screen readers when the dialog opens. */
  description?: ReactNode;
  children?: ReactNode;
  /** The buttons, primary action last. */
  footer?: ReactNode;
  size?: "sm" | "md" | "lg";
  /** For a dialog that must not close by itself, like a confirmation that is running. */
  dismissible?: boolean;
  /** Where focus goes when the dialog opens; by default the first focusable element. */
  initialFocus?: RefObject<HTMLElement | null>;
}

const widths = { sm: "w-[400px]", md: "w-[520px]", lg: "w-[680px]" } as const;

/** A modal dialog: focus moves in and is kept there, Esc and the close button close it, focus returns after. */
export function Dialog({
  open,
  onOpenChange,
  title,
  description,
  children,
  footer,
  size = "md",
  dismissible = true,
  initialFocus,
}: DialogProps) {
  // Radix gives the focus back to a Dialog.Trigger only; these dialogs open from any button, a menu or a shortcut.
  const returnFocus = useRef<HTMLElement | null>(null);
  return (
    <DialogPrimitive.Root open={open} onOpenChange={onOpenChange}>
      <DialogPrimitive.Portal>
        <DialogPrimitive.Overlay className="fixed inset-0 z-40 animate-fade-in bg-overlay" />
        <DialogPrimitive.Content
          {...(description ? {} : { "aria-describedby": undefined })}
          onOpenAutoFocus={(event) => {
            returnFocus.current =
              document.activeElement instanceof HTMLElement ? document.activeElement : null;
            if (initialFocus?.current) {
              event.preventDefault();
              initialFocus.current.focus();
            }
          }}
          onCloseAutoFocus={(event) => {
            const target = returnFocus.current;
            if (target?.isConnected) {
              event.preventDefault();
              target.focus();
            }
          }}
          onEscapeKeyDown={(event) => {
            if (!dismissible) event.preventDefault();
          }}
          onInteractOutside={(event) => {
            if (!dismissible) event.preventDefault();
          }}
          className={cn(
            "fixed top-1/2 left-1/2 z-50 flex max-h-[calc(100vh-64px)] max-w-[calc(100vw-64px)] -translate-x-1/2 -translate-y-1/2 flex-col",
            "animate-pop-in rounded-card border border-border bg-raised shadow-pop",
            widths[size],
          )}
        >
          <div className="flex items-start justify-between gap-4 px-6 pt-5">
            <div className="flex flex-col gap-1">
              <DialogPrimitive.Title className="text-lg font-semibold text-text">
                {title}
              </DialogPrimitive.Title>
              {description && (
                <DialogPrimitive.Description className="text-sm text-muted">
                  {description}
                </DialogPrimitive.Description>
              )}
            </div>
            {dismissible && (
              <DialogPrimitive.Close asChild>
                <IconButton
                  label={t("ui.close")}
                  icon={<X strokeWidth={2} />}
                  size="sm"
                  noTooltip
                  className="-mr-2"
                />
              </DialogPrimitive.Close>
            )}
          </div>
          {children && <div className="min-h-0 overflow-y-auto px-6 pt-4">{children}</div>}
          {footer && <div className="flex justify-end gap-2 px-6 pt-6 pb-5">{footer}</div>}
          {!footer && <div className="pb-5" />}
        </DialogPrimitive.Content>
      </DialogPrimitive.Portal>
    </DialogPrimitive.Root>
  );
}
