/** A running profile's cookies, stored data and pages (the editor's Data tab, the Check screen). */

import { call } from "./invoke";
import type { LeakReport } from "./leak-types";

export type CookieFormat = "json" | "netscape";

export type StorageKind =
  | "cookies"
  | "local_storage"
  | "session_storage"
  | "indexed_db"
  | "cache_storage"
  | "service_workers"
  | "file_systems"
  | "http_cache"
  | "history";

export const dataApi = {
  cookieCount: (id: string) => call<number>("cookies_count", { id }),
  /** Stores the cookies of `text`; resolves to how many were stored. */
  importCookies: (id: string, format: CookieFormat, text: string) => call<number>("cookies_import", { id, format, text }),
  /** Writes every cookie to the Downloads folder; resolves to the file's path. */
  exportCookies: (id: string, format: CookieFormat, fileName: string) =>
    call<string>("cookies_export", { id, format, file_name: fileName }),
  clear: (id: string, types: StorageKind[]) => call<number>("storage_clear", { id, types }),
  /** Opens `url` in a new tab of the running profile. */
  openPage: (id: string, url: string) => call<void>("pages_open", { id, url }),
  checkLeaks: (id: string) => call<LeakReport>("profile_check_leaks", { id }),
};
