import { en, type MessageKey } from "./en";

export type { MessageKey };

/**
 * Returns the string for `key`, with each `{name}` replaced by `params[name]`.
 * Only English ships in v1; the catalog is the single place to add a language later.
 */
export function t(key: MessageKey, params: Record<string, string | number> = {}): string {
  return en[key].replace(/\{(\w+)\}/g, (match, name: string) => {
    const value = params[name];
    return value === undefined ? match : String(value);
  });
}
