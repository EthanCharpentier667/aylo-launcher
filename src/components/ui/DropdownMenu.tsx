import { DropdownMenu as MenuPrimitive } from "radix-ui";
import type { ReactNode } from "react";
import { cn } from "@/lib/cn";

export const DropdownMenu = MenuPrimitive.Root;
export const DropdownMenuTrigger = MenuPrimitive.Trigger;

export function DropdownMenuContent({
  children,
  align = "end",
}: {
  children: ReactNode;
  align?: "start" | "center" | "end";
}) {
  return (
    <MenuPrimitive.Portal>
      <MenuPrimitive.Content
        align={align}
        sideOffset={4}
        className="z-50 min-w-48 animate-fade-in rounded-control border border-border bg-raised p-1 shadow-pop"
      >
        {children}
      </MenuPrimitive.Content>
    </MenuPrimitive.Portal>
  );
}

export interface DropdownMenuItemProps {
  children: ReactNode;
  onSelect: () => void;
  icon?: ReactNode;
  /** A keyboard shortcut shown on the right, for information. */
  shortcut?: string;
  tone?: "default" | "danger";
  disabled?: boolean;
}

export function DropdownMenuItem({
  children,
  onSelect,
  icon,
  shortcut,
  tone = "default",
  disabled,
}: DropdownMenuItemProps) {
  return (
    <MenuPrimitive.Item
      onSelect={onSelect}
      {...(disabled === undefined ? {} : { disabled })}
      className={cn(
        "flex h-8 items-center gap-2 rounded-[6px] px-2 text-sm outline-none select-none [&_svg]:size-4",
        "data-[disabled]:opacity-50 data-[highlighted]:bg-hover",
        tone === "danger" ? "text-danger" : "text-text [&_svg]:text-muted",
      )}
    >
      {icon}
      <span className="flex-1">{children}</span>
      {shortcut && <span className="font-mono text-xs text-faint">{shortcut}</span>}
    </MenuPrimitive.Item>
  );
}

export function DropdownMenuSeparator() {
  return <MenuPrimitive.Separator className="my-1 h-px bg-border" />;
}
