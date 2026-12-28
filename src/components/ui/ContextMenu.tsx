import { ContextMenu as MenuPrimitive } from "radix-ui";
import type { ReactNode } from "react";
import { menuContentClass, menuItemClass, menuSeparatorClass } from "./menu-classes";
import { MenuItemContent, type MenuItemProps } from "./MenuItemContent";

/** The menu a right-click opens on its trigger, at the pointer. The same actions must be reachable without it. */
export const ContextMenu = MenuPrimitive.Root;
export const ContextMenuTrigger = MenuPrimitive.Trigger;

export function ContextMenuContent({ children }: { children: ReactNode }) {
  return (
    <MenuPrimitive.Portal>
      <MenuPrimitive.Content className={menuContentClass}>{children}</MenuPrimitive.Content>
    </MenuPrimitive.Portal>
  );
}

export function ContextMenuItem({ onSelect, disabled, tone, ...content }: MenuItemProps) {
  return (
    <MenuPrimitive.Item
      onSelect={onSelect}
      {...(disabled === undefined ? {} : { disabled })}
      className={menuItemClass(tone)}
    >
      <MenuItemContent {...content} />
    </MenuPrimitive.Item>
  );
}

export function ContextMenuSeparator() {
  return <MenuPrimitive.Separator className={menuSeparatorClass} />;
}
