import type { ComponentProps, ReactNode } from "react";
import { cn } from "@/lib/cn";
import { Tooltip } from "./Tooltip";

export interface IconButtonProps extends Omit<ComponentProps<"button">, "children"> {
  /** The accessible name, also shown as the tooltip. Required: an icon alone says nothing to a screen reader. */
  label: string;
  icon: ReactNode;
  size?: "sm" | "md";
  /** Hide the tooltip, for example when a menu opens from the button. */
  noTooltip?: boolean;
}

/** A square button with only an icon, a tooltip and an accessible label. */
export function IconButton({
  label,
  icon,
  size = "md",
  noTooltip = false,
  className,
  type = "button",
  ...props
}: IconButtonProps) {
  const button = (
    <button
      type={type}
      aria-label={label}
      className={cn(
        "inline-flex shrink-0 items-center justify-center rounded-control text-muted",
        "transition-colors duration-150 ease-out hover:bg-hover hover:text-text",
        "disabled:pointer-events-none disabled:opacity-50",
        size === "sm" ? "size-7 [&_svg]:size-3.5" : "size-8 [&_svg]:size-4",
        className,
      )}
      {...props}
    >
      {icon}
    </button>
  );
  return noTooltip ? button : <Tooltip content={label}>{button}</Tooltip>;
}
