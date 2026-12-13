const UNITS = ["B", "KB", "MB", "GB", "TB"] as const;

/** A size for people: `83 MB`, `1.2 GB`. Decimal units, as file managers show them. */
export function formatBytes(bytes: number): string {
  let value = Math.max(0, bytes);
  let unit = 0;
  while (value >= 1000 && unit < UNITS.length - 1) {
    value /= 1000;
    unit += 1;
  }
  const digits = unit === 0 || value >= 100 ? 0 : value >= 10 ? 0 : 1;
  return `${value.toFixed(digits)} ${UNITS[unit] ?? "B"}`;
}

/** Seconds left at `bytesPerSecond` to receive `remaining` bytes, or `null` while the speed is unknown. */
export function secondsLeft(remaining: number, bytesPerSecond: number): number | null {
  if (bytesPerSecond <= 0) return null;
  return Math.max(0, Math.ceil(remaining / bytesPerSecond));
}

const dateFormat = new Intl.DateTimeFormat(undefined, { dateStyle: "medium" });
const timeFormat = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });

/** A day: `13 Dec 2026`. */
export function formatDate(value: string | number): string {
  return dateFormat.format(new Date(value));
}

/** A moment: `13 Dec 2026, 22:01`. */
export function formatDateTime(value: string | number): string {
  return timeFormat.format(new Date(value));
}
