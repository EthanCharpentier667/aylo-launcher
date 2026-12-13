import { Loader2 } from "lucide-react";
import type { ComponentProps, ReactNode } from "react";
import { cn } from "@/lib/cn";

export type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";
export type ButtonSize = "sm" | "md" | "lg";

const variants: Record<ButtonVariant, string> = {
  primary: "bg-accent text-accent-text hover:bg-accent-hover",
  secondary: "border border-border-strong bg-raised text-text hover:bg-hover",
  ghost: "text-text hover:bg-hover",
  danger: "bg-danger text-danger-text hover:bg-danger-hover",
};

const sizes: Record<ButtonSize, string> = {
  sm: "h-7 gap-1.5 px-2.5 text-xs [&_svg]:size-3.5",
  md: "h-8 gap-2 px-3 text-sm [&_svg]:size-4",
  lg: "h-10 gap-2 px-4 text-sm [&_svg]:size-4",
};

export interface ButtonProps extends ComponentProps<"button"> {
  variant?: ButtonVariant;
  size?: ButtonSize;
  /** Shows a spinner, keeps the label, and blocks clicks. */
  loading?: boolean;
  /** An icon before the label. */
  icon?: ReactNode;
}

/** A button. Use one `primary` per view, for its main action. Its label is a verb: "Install 0.1.0". */
export function Button({
  variant = "secondary",
  size = "md",
  loading = false,
  icon,
  disabled,
  className,
  children,
  type = "button",
  ...props
}: ButtonProps) {
  return (
    <button
      type={type}
      disabled={(disabled ?? false) || loading}
      aria-busy={loading || undefined}
      className={cn(
        "inline-flex shrink-0 items-center justify-center rounded-control font-medium whitespace-nowrap",
        "transition-colors duration-150 ease-out disabled:pointer-events-none disabled:opacity-50",
        "[&_svg]:shrink-0",
        variants[variant],
        sizes[size],
        className,
      )}
      {...props}
    >
      {loading ? <Loader2 aria-hidden className="animate-spin" strokeWidth={2} /> : icon}
      {children}
    </button>
  );
}
