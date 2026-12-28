import type { ReactNode } from "react";

/** An item of a menu, whatever opens it: a button (DropdownMenu) or a right-click (ContextMenu). */
export interface MenuItemProps {
  children: ReactNode;
  onSelect: () => void;
  icon?: ReactNode;
  /** A keyboard shortcut shown on the right, for information. */
  shortcut?: string;
  tone?: "default" | "danger";
  disabled?: boolean;
}

/** What an item shows. */
export function MenuItemContent({
  icon,
  children,
  shortcut,
}: Pick<MenuItemProps, "icon" | "children" | "shortcut">) {
  return (
    <>
      {icon}
      <span className="flex-1">{children}</span>
      {shortcut && <span className="font-mono text-xs text-faint">{shortcut}</span>}
    </>
  );
}
