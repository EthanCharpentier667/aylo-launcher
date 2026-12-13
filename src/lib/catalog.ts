import type { AppError } from "./ipc";
import { call } from "./ipc";

/** Mirrors `src-tauri/src/catalog`. */
export type Channel = "stable" | "preview" | "nightly";

export interface Platform {
  os: "linux" | "macos" | "windows";
  arch: "x86_64" | "arm64";
}

export interface EngineAsset {
  name: string;
  url: string;
  /** Bytes. */
  size: number;
  checksumsUrl: string;
}

export interface EngineRelease {
  /** SemVer; a nightly's includes its suffix: `0.1.0-alpha.1-nightly.bb09878`. */
  version: string;
  channel: Channel;
  tag: string;
  /** RFC 3339. */
  publishedAt: string | null;
  notesUrl: string;
  /** `null` when this machine has no build: `unavailable` says why. */
  asset: EngineAsset | null;
  unavailable: string | null;
}

export interface Catalog {
  /** The versions of the enabled channels, newest first. */
  releases: EngineRelease[];
  /** Milliseconds since the Unix epoch. */
  fetchedAt: number;
  /** From the cache, because GitHub could not be asked: `problem` says why. */
  stale: boolean;
  problem: AppError | null;
  platform: Platform | null;
  hasStable: boolean;
}

/**
 * The engine versions. The list is cached for 10 minutes; `force` asks GitHub again. Offline, the cached list comes
 * back with `stale`. Rejects with `offline`, `rate_limited` or `http` only when there is no cached list.
 */
export function getCatalog(force = false): Promise<Catalog> {
  return call<Catalog>("get_catalog", { force });
}
