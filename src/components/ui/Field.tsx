import { useId, type ComponentProps, type ReactNode } from "react";
import { cn } from "@/lib/cn";

const controlBase =
  "h-8 w-full rounded-control border bg-surface px-2.5 text-sm text-text placeholder:text-faint " +
  "transition-colors duration-150 ease-out hover:border-faint disabled:opacity-50 " +
  "focus-visible:border-focus focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-focus/40";

export interface InputProps extends ComponentProps<"input"> {
  invalid?: boolean;
  /** Paths and versions are set in the monospace face. */
  mono?: boolean;
}

export function Input({ invalid = false, mono = false, className, ...props }: InputProps) {
  return (
    <input
      aria-invalid={invalid || undefined}
      className={cn(
        controlBase,
        invalid ? "border-danger" : "border-border-strong",
        mono && "font-mono text-xs",
        className,
      )}
      {...props}
    />
  );
}

export interface FieldProps {
  label: ReactNode;
  /** Help under the control. */
  hint?: ReactNode;
  /** The error, in place of the hint. Says what is wrong and how to fix it. */
  error?: ReactNode;
  /** Receives the ids that tie the label, hint and error to the control. */
  children: (ids: {
    id: string;
    "aria-describedby": string | undefined;
    invalid: boolean;
  }) => ReactNode;
  className?: string;
}

/** A label, a control, and its hint or error, tied together for screen readers. */
export function Field({ label, hint, error, children, className }: FieldProps) {
  const id = useId();
  const describedBy = error ? `${id}-error` : hint ? `${id}-hint` : undefined;
  return (
    <div className={cn("flex flex-col gap-1.5", className)}>
      <label htmlFor={id} className="text-xs font-medium text-muted">
        {label}
      </label>
      {children({ id, "aria-describedby": describedBy, invalid: Boolean(error) })}
      {error ? (
        <p id={`${id}-error`} className="text-xs text-danger">
          {error}
        </p>
      ) : hint ? (
        <p id={`${id}-hint`} className="text-xs text-faint">
          {hint}
        </p>
      ) : null}
    </div>
  );
}
