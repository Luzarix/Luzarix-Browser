/** `folders` group: the folders of the profiles, the empty ones too. */

import { call } from "./invoke";
import type { ProfileColor } from "./types";

export interface FolderInfo {
  name: string;
  color?: ProfileColor;
  profiles: number;
}

export const foldersApi = {
  /** Every folder, ordered by name. */
  list: () => call<FolderInfo[]>("folders_list"),
  create: (name: string, color?: ProfileColor) => call<FolderInfo>("folders_create", { name, color }),
  /** With all of its profiles, running ones too. */
  rename: (folder: string, name: string, force = false) => call<FolderInfo>("folders_rename", { folder, name, force }),
  setColor: (folder: string, color?: ProfileColor) => call<FolderInfo>("folders_set_color", { folder, color }),
  /** Its profiles stay, in no folder; resolves to how many there were. */
  remove: (folder: string, force = false) => call<number>("folders_delete", { folder, force }),
};
