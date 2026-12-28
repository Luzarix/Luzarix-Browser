/** The folders as the panel and the menus show them. Pure functions. */

import type { FolderInfo } from "@/shared/api/folders";
import type { ProfileColor, ProfileRow } from "@/shared/api/types";

export interface Folder {
  name: string;
  color?: ProfileColor;
  count: number;
}

export interface FolderList {
  /** Ordered by name, numbers in their numeric order. */
  folders: Folder[];
  /** Profiles without a folder. */
  root: number;
  total: number;
}

/** Longest name, characters. */
export const LONGEST_NAME = 128;

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

/** What two spellings of one folder have in common. */
export function folderKey(name: string): string {
  return name.trim().toLowerCase();
}

/** The folders the service keeps (`null`: not read, or a service that keeps none, whose folders are those the profiles
 * name) with the profiles in them now. */
export function folderList(kept: FolderInfo[] | null, rows: ProfileRow[]): FolderList {
  const folders = new Map<string, Folder>((kept ?? []).map(({ name, color }) => [folderKey(name), { name, color, count: 0 }]));
  let root = 0;
  for (const { folder: name } of rows) {
    if (!name) {
      root += 1;
      continue;
    }
    const folder = folders.get(folderKey(name));
    if (folder) folder.count += 1;
    else if (!kept) folders.set(folderKey(name), { name, count: 1 });
  }
  return { folders: [...folders.values()].sort((a, b) => collator.compare(a.name, b.name)), root, total: rows.length };
}

/** Why a folder cannot have this name; `current`: the name of the folder that is renamed. */
export function nameProblem(name: string, folders: Folder[], current?: string): "taken" | null {
  const key = folderKey(name);
  if (current !== undefined && key === folderKey(current)) return null;
  return folders.some((folder) => folderKey(folder.name) === key) ? "taken" : null;
}

/** The ids of the profiles of a folder, in the order given. */
export function idsIn(rows: ProfileRow[], folder: string): string[] {
  return rows.filter((row) => row.folder && folderKey(row.folder) === folderKey(folder)).map((row) => row.id);
}

/** What is taken along when the row `id` is dragged: all selected ones when it is one of them. */
export function dragged(id: string, selected: ReadonlySet<string>): string[] {
  return selected.has(id) ? [...selected] : [id];
}
