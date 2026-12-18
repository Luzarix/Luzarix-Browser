/** Cookie text as the Data tab handles it: which format a pasted or chosen text is, and export file names. */

import type { CookieFormat, StorageKind } from "@/shared/api/data";

/** JSON when the text starts as JSON does, else Netscape `cookies.txt`. */
export function formatOf(text: string): CookieFormat {
  return /^\s*[[{]/.test(text) ? "json" : "netscape";
}

/** `<profile> cookies <date>.json` (or `.txt`). */
export function exportName(profile: string, format: CookieFormat, now: Date): string {
  const date = now.toISOString().slice(0, 10);
  return `${profile} cookies ${date}.${format === "json" ? "json" : "txt"}`;
}

/** The groups of the Clear block and the kinds of stored data each clears. */
export const CLEAR_GROUPS: Record<"cookies" | "site_data" | "cache" | "history", StorageKind[]> = {
  cookies: ["cookies"],
  site_data: ["local_storage", "session_storage", "indexed_db", "cache_storage", "service_workers", "file_systems"],
  cache: ["http_cache"],
  history: ["history"],
};

export type ClearGroup = keyof typeof CLEAR_GROUPS;

export function kindsOf(groups: ClearGroup[]): StorageKind[] {
  return groups.flatMap((group) => CLEAR_GROUPS[group]);
}
