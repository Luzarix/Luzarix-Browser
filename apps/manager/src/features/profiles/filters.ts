/** Folders, search and filters of the profile table. Pure functions. */

import type { OsName, ProfileRow } from "@/shared/api/types";
import { isActive } from "./store";

/** All profiles, the ones without a folder, or one folder. */
export type FolderChoice = { kind: "all" } | { kind: "root" } | { kind: "folder"; name: string };

export type StatusChoice = "all" | "running" | "stopped";

export interface Filter {
  folder: FolderChoice;
  status: StatusChoice;
  os: "all" | OsName;
  search: string;
}

export const NO_FILTER: Filter = { folder: { kind: "all" }, status: "all", os: "all", search: "" };

/** Whether anything but the folder narrows the list. */
export function isNarrowed(filter: Filter): boolean {
  return filter.status !== "all" || filter.os !== "all" || filter.search.trim() !== "";
}

function inFolder(row: ProfileRow, folder: FolderChoice): boolean {
  if (folder.kind === "all") return true;
  if (folder.kind === "root") return !row.folder;
  return row.folder === folder.name;
}

function matches(row: ProfileRow, words: string[]): boolean {
  if (words.length === 0) return true;
  const text = [row.name, row.folder ?? "", ...(row.tags ?? []), row.id].join("\n").toLowerCase();
  return words.every((word) => text.includes(word));
}

/** The rows the table shows, in the order given. */
export function applyFilter(rows: ProfileRow[], filter: Filter): ProfileRow[] {
  const words = filter.search.toLowerCase().split(/\s+/).filter(Boolean);
  return rows.filter(
    (row) =>
      inFolder(row, filter.folder) &&
      (filter.status === "all" || (filter.status === "running") === isActive(row.status)) &&
      (filter.os === "all" || row.os === filter.os) &&
      matches(row, words),
  );
}

export interface FolderCount {
  name: string;
  count: number;
}

/** Folder names with their profile counts (ordered by name), and the count of profiles without a folder. */
export function folderCounts(rows: ProfileRow[]): { folders: FolderCount[]; root: number } {
  const counts = new Map<string, number>();
  let root = 0;
  for (const row of rows) {
    if (row.folder) counts.set(row.folder, (counts.get(row.folder) ?? 0) + 1);
    else root += 1;
  }
  const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });
  const folders = [...counts].map(([name, count]) => ({ name, count })).sort((a, b) => collator.compare(a.name, b.name));
  return { folders, root };
}
