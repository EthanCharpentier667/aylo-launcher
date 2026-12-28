import { cn } from "@/lib/cn";

/** The looks of a menu, whatever opens it: a button (DropdownMenu) or a right-click (ContextMenu). */
export const menuContentClass =
  "z-50 min-w-48 animate-fade-in rounded-control border border-border bg-raised p-1 shadow-pop";

export const menuSeparatorClass = "my-1 h-px bg-border";

export function menuItemClass(tone: "default" | "danger" = "default") {
  return cn(
    "flex h-8 items-center gap-2 rounded-[6px] px-2 text-sm outline-none select-none [&_svg]:size-4",
    "data-[disabled]:opacity-50 data-[highlighted]:bg-hover",
    tone === "danger" ? "text-danger" : "text-text [&_svg]:text-muted",
  );
}
