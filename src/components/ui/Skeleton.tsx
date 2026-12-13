import type { ComponentProps } from "react";
import { cn } from "@/lib/cn";

/** A placeholder in the shape of the content that is loading. Hidden from screen readers: announce loading once. */
export function Skeleton({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      aria-hidden
      className={cn(
        "animate-shimmer rounded-control bg-[linear-gradient(90deg,var(--c-hover)_25%,var(--c-raised)_50%,var(--c-hover)_75%)] bg-[length:200%_100%]",
        className,
      )}
      {...props}
    />
  );
}
