import { Check, ChevronDown } from "lucide-react";
import { Select as SelectPrimitive } from "radix-ui";
import { cn } from "@/lib/cn";

export interface SelectOption {
  value: string;
  label: string;
  disabled?: boolean;
}

export interface SelectProps {
  value: string;
  onValueChange: (value: string) => void;
  options: SelectOption[];
  id?: string;
  "aria-label"?: string;
  "aria-describedby"?: string | undefined;
  placeholder?: string;
  disabled?: boolean;
  className?: string;
}

/** A list to pick one value from, with the keyboard behaviour of a native select. */
export function Select({
  value,
  onValueChange,
  options,
  placeholder,
  disabled,
  className,
  ...aria
}: SelectProps) {
  return (
    <SelectPrimitive.Root
      value={value}
      onValueChange={onValueChange}
      {...(disabled === undefined ? {} : { disabled })}
    >
      <SelectPrimitive.Trigger
        {...aria}
        className={cn(
          "inline-flex h-8 w-full items-center justify-between gap-2 rounded-control border border-border-strong bg-surface px-2.5 text-sm text-text",
          "transition-colors duration-150 ease-out hover:border-faint disabled:opacity-50",
          "data-[placeholder]:text-faint",
          className,
        )}
      >
        <SelectPrimitive.Value {...(placeholder === undefined ? {} : { placeholder })} />
        <SelectPrimitive.Icon>
          <ChevronDown aria-hidden className="size-4 text-muted" strokeWidth={2} />
        </SelectPrimitive.Icon>
      </SelectPrimitive.Trigger>
      <SelectPrimitive.Portal>
        <SelectPrimitive.Content
          position="popper"
          sideOffset={4}
          className="z-50 max-h-72 min-w-(--radix-select-trigger-width) animate-fade-in overflow-hidden rounded-control border border-border bg-raised shadow-pop"
        >
          <SelectPrimitive.Viewport className="p-1">
            {options.map((option) => (
              <SelectPrimitive.Item
                key={option.value}
                value={option.value}
                {...(option.disabled === undefined ? {} : { disabled: option.disabled })}
                className={cn(
                  "relative flex h-8 items-center rounded-[6px] pr-2 pl-7 text-sm text-text outline-none select-none",
                  "data-[disabled]:opacity-50 data-[highlighted]:bg-hover",
                )}
              >
                <SelectPrimitive.ItemIndicator className="absolute left-2">
                  <Check aria-hidden className="size-3.5 text-accent-fg" strokeWidth={2} />
                </SelectPrimitive.ItemIndicator>
                <SelectPrimitive.ItemText>{option.label}</SelectPrimitive.ItemText>
              </SelectPrimitive.Item>
            ))}
          </SelectPrimitive.Viewport>
        </SelectPrimitive.Content>
      </SelectPrimitive.Portal>
    </SelectPrimitive.Root>
  );
}
