import { Switch as SwitchPrimitive } from "radix-ui";
import { useId, type ReactNode } from "react";

export interface SwitchProps {
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
  label: ReactNode;
  description?: ReactNode;
  disabled?: boolean;
}

/** An on/off setting that applies at once (a checkbox is for choices confirmed later). */
export function Switch({ checked, onCheckedChange, label, description, disabled }: SwitchProps) {
  const id = useId();
  return (
    <div className="flex items-center justify-between gap-4">
      <div className="flex flex-col gap-0.5">
        <label htmlFor={id} className="text-sm text-text">
          {label}
        </label>
        {description && (
          <p id={`${id}-description`} className="text-xs text-muted">
            {description}
          </p>
        )}
      </div>
      <SwitchPrimitive.Root
        id={id}
        checked={checked}
        onCheckedChange={onCheckedChange}
        {...(disabled === undefined ? {} : { disabled })}
        {...(description ? { "aria-describedby": `${id}-description` } : {})}
        className="relative inline-flex h-5 w-9 shrink-0 items-center rounded-full border border-border-strong bg-hover transition-colors duration-150 ease-out disabled:opacity-50 data-[state=checked]:border-accent data-[state=checked]:bg-accent"
      >
        <SwitchPrimitive.Thumb className="shadow-sm block size-3.5 translate-x-0.5 rounded-full bg-text transition-transform duration-150 ease-out data-[state=checked]:translate-x-[18px] data-[state=checked]:bg-accent-text" />
      </SwitchPrimitive.Root>
    </div>
  );
}
