import { useMemo } from "react";
import { cn } from "@/lib/cn";
import { coverFor } from "./cover";

export interface ProjectCoverProps {
  name: string;
  className?: string;
  /** Greyed, for a project whose folder is missing. */
  muted?: boolean;
}

/** The one bold element of the launcher: every game gets its own gradient and initials, from its name. */
export function ProjectCover({ name, className, muted = false }: ProjectCoverProps) {
  const cover = useMemo(() => coverFor(name), [name]);
  return (
    <div
      aria-hidden
      className={cn(
        "relative flex items-center justify-center overflow-hidden",
        muted && "grayscale",
        className,
      )}
      style={{ backgroundImage: `linear-gradient(${cover.angle}deg, ${cover.from}, ${cover.to})` }}
    >
      <div className="absolute inset-0 bg-[radial-gradient(circle_at_30%_20%,rgb(255_255_255/0.18),transparent_60%)]" />
      <span className="relative text-2xl font-bold tracking-tight text-white [text-shadow:0_1px_2px_rgb(0_0_0/0.25)]">
        {cover.initials}
      </span>
    </div>
  );
}
