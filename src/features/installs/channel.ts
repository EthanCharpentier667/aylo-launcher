import type { Channel } from "@/lib/catalog";
import { t } from "@/i18n";

/** The channel of a version not in the list: a nightly's version says so; any other prerelease is a preview. */
export function channelOf(version: string): Channel {
  if (/-nightly\b|\bnightly\./.test(version)) return "nightly";
  return version.includes("-") ? "preview" : "stable";
}

export function channelLabel(channel: Channel): string {
  return t(`installs.channel.${channel}`);
}
