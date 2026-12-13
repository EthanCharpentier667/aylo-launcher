/**
 * The generated project cover: a gradient seeded by the project's name, with its initials. The same name always gives
 * the same cover, so a game keeps its identity across launches and machines.
 */
export interface Cover {
  /** Up to two letters, upper case. */
  initials: string;
  /** Two colours, as CSS `oklch()` strings. */
  from: string;
  to: string;
  /** The gradient's angle, in degrees. */
  angle: number;
}

/** FNV-1a: a small, stable 32-bit hash; good enough to spread names over hues. */
export function hashName(name: string): number {
  let hash = 0x811c9dc5;
  for (const char of name.normalize("NFC").toLowerCase()) {
    hash ^= char.codePointAt(0) ?? 0;
    hash = Math.imul(hash, 0x01000193) >>> 0;
  }
  return hash >>> 0;
}

const graphemes = new Intl.Segmenter(undefined, { granularity: "grapheme" });

/** "Star Catcher" gives "SC", "my_game" gives "MG", "pong" gives "PO". */
export function initialsOf(name: string): string {
  const words = name
    .trim()
    .split(/[\s_\-.]+|(?<=[a-z])(?=[A-Z])/u)
    .filter((word) => /[\p{L}\p{N}]/u.test(word));
  const letters = (word: string) =>
    Array.from(graphemes.segment(word), (part) => part.segment).filter((c) =>
      /[\p{L}\p{N}]/u.test(c),
    );
  if (words.length === 0) return "?";
  if (words.length === 1)
    return (
      letters(words[0] ?? "")
        .slice(0, 2)
        .join("")
        .toUpperCase() || "?"
    );
  return ((letters(words[0] ?? "")[0] ?? "") + (letters(words[1] ?? "")[0] ?? "")).toUpperCase();
}

/**
 * The cover of a project. Lightness stays between 0.42 and 0.52 so the white initials keep at least a 3:1 contrast
 * (large text, WCAG AA) on every hue.
 */
export function coverFor(name: string): Cover {
  const hash = hashName(name);
  const hue = hash % 360;
  // The second hue is 40 to 100 degrees away, on either side: related, never muddy.
  const shift = 40 + ((hash >>> 9) % 61);
  const hue2 = (hue + ((hash >>> 16) & 1 ? shift : 360 - shift)) % 360;
  const angle = 115 + ((hash >>> 20) % 6) * 15;
  return {
    initials: initialsOf(name),
    from: `oklch(0.52 0.15 ${hue})`,
    to: `oklch(0.42 0.13 ${hue2})`,
    angle,
  };
}
