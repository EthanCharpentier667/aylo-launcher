import type { ComponentProps } from "react";
import { cn } from "@/lib/cn";

/** A surface with a 1 px border and the card radius. */
export function Card({ className, ...props }: ComponentProps<"div">) {
  return (
    <div className={cn("rounded-card border border-border bg-surface", className)} {...props} />
  );
}
