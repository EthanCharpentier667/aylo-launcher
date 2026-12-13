import { clsx, type ClassValue } from "clsx";
import { extendTailwindMerge } from "tailwind-merge";

const merge = extendTailwindMerge({
  extend: {
    classGroups: {
      "font-size": [{ text: ["xs", "sm", "lg", "2xl"] }],
      rounded: [{ rounded: ["control", "card", "full"] }],
    },
  },
});

/** Joins class names and lets the last Tailwind class of a group win. */
export function cn(...inputs: ClassValue[]): string {
  return merge(clsx(inputs));
}
