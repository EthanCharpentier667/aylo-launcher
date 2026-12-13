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

/** The UI is in English in v1 (D10): dates and times follow it, not the system language. */
const LOCALE = "en";

const dateFormat = new Intl.DateTimeFormat(LOCALE, { dateStyle: "medium" });
const timeFormat = new Intl.DateTimeFormat(LOCALE, { dateStyle: "medium", timeStyle: "short" });

/** A day: `13 Dec 2026`. */
export function formatDate(value: string | number): string {
  return dateFormat.format(new Date(value));
}

/** A moment: `13 Dec 2026, 22:01`. */
export function formatDateTime(value: string | number): string {
  return timeFormat.format(new Date(value));
}

const relativeFormat = new Intl.RelativeTimeFormat(LOCALE, { numeric: "auto" });
const STEPS: [Intl.RelativeTimeFormatUnit, number][] = [
  ["second", 60],
  ["minute", 60],
  ["hour", 24],
  ["day", 7],
  ["week", 4.35],
  ["month", 12],
  ["year", Number.POSITIVE_INFINITY],
];

/** A moment relative to `now`: `5 minutes ago`, `yesterday`, `last month`. */
export function formatRelative(at: number, now = Date.now()): string {
  let value = (at - now) / 1000;
  for (const [unit, size] of STEPS) {
    if (Math.abs(value) < size) {
      return relativeFormat.format(Math.round(value), unit);
    }
    value /= size;
  }
  return relativeFormat.format(Math.round(value), "year");
}
