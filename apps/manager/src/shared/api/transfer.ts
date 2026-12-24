/** Profile transfer (plan §4.6): `.lbprofile` files written to the Downloads folder, previewed and imported. */

import { call } from "./invoke";
import type { OsName, ProfileSummary } from "./types";

export interface ExportInclude {
  history: boolean;
  passwords: boolean;
  proxy: boolean;
  extensions: boolean;
  /** HTTP, code and GPU caches: an exact copy, a much larger file. */
  caches: boolean;
}

export type Protection = { recipients: string[] } | { password: string };

export type TransferMode = "move" | "copy";

export interface ExportResult {
  path: string;
  size_bytes: number;
  sha256: string;
  [rest: string]: unknown;
}

export interface ExportPreview {
  profiles: { id: string; name: string; parts: Record<string, number>; sites?: Record<string, number> }[];
}

export interface ImportPreview {
  sender: { name?: string; key_fingerprint: string; known: boolean; trusted: boolean; own?: boolean };
  created_at: string;
  mode: TransferMode;
  min_engine: string;
  profiles: {
    id: string;
    name: string;
    revision: number;
    existing_revision?: number;
    os: OsName;
    parts: Record<string, number>;
    sites?: Record<string, number>;
    extensions?: string[];
  }[];
  warnings?: { profile?: string; message_key: string; args?: Record<string, string> }[];
}

export interface ImportResult {
  profiles: ProfileSummary[];
  engine_installed?: string;
}

export type OnConflict = "update" | "copy";

export const transferApi = {
  /** What the profiles hold, by part and by site. */
  sizes: (ids: string[]) => call<ExportPreview>("transfer_sizes", { ids }),
  /** Writes the stopped profiles `ids` to `<Downloads>/<fileName>.lbprofile`. */
  export: (ids: string[], fileName: string, include: ExportInclude, protect: Protection, mode: TransferMode, excluded: string[]) =>
    call<ExportResult>("transfer_export", { request: { ids, file_name: fileName, include, protect, mode, exclude_sites: excluded } }),
  preview: (path: string, password?: string) => call<ImportPreview>("transfer_preview", { path, password }),
  import: (path: string, password: string | undefined, onConflict: OnConflict, enableExtensions: boolean) =>
    call<ImportResult>("transfer_import", { path, password, on_conflict: onConflict, enable_extensions: enableExtensions }),
};
