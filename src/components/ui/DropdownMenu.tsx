import { DropdownMenu as MenuPrimitive } from "radix-ui";
import type { ReactNode } from "react";
import { menuContentClass, menuItemClass, menuSeparatorClass } from "./menu-classes";
import { MenuItemContent, type MenuItemProps } from "./MenuItemContent";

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
      <MenuPrimitive.Content align={align} sideOffset={4} className={menuContentClass}>
        {children}
      </MenuPrimitive.Content>
    </MenuPrimitive.Portal>
  );
}

export function DropdownMenuItem({ onSelect, disabled, tone, ...content }: MenuItemProps) {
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

export function DropdownMenuSeparator() {
  return <MenuPrimitive.Separator className={menuSeparatorClass} />;
}
