/** What the menus offer with folders. */

import { Circle, CircleOff, Folder, FolderPlus, Inbox, Palette, Pencil, Play, Plus, Square, Trash2 } from "lucide-react";
import type { ProfileColor } from "@/shared/api/types";
import type { MenuItem } from "@/shared/ui/menu";
import { COLOR_MARKS } from "../marks";
import { folderKey, type Folder as Row } from "./list";

type Translate = (key: string) => string;

const COLORS = Object.keys(COLOR_MARKS) as ProfileColor[];

export interface FolderMenuActions {
  /** Opens the dialog of a new profile in it. */
  onNewProfile: () => void;
  onStart: () => void;
  onStop: () => void;
  onRename: () => void;
  onColor: (color?: ProfileColor) => void;
  onDelete: () => void;
}

/** The menu of a folder; `able`: whether any of its profiles can be started, and stopped. */
export function folderItems(t: Translate, folder: Row, able: { start: boolean; stop: boolean }, actions: FolderMenuActions): MenuItem[] {
  const colors: MenuItem[] = COLORS.map((color) => ({
    label: t(`color.${color}`), icon: Circle, tint: COLOR_MARKS[color], checked: folder.color === color, onSelect: () => actions.onColor(color),
  }));
  return [
    { label: t("folders.new_profile"), icon: Plus, onSelect: actions.onNewProfile },
    { label: t("folders.start_all"), icon: Play, disabled: !able.start, onSelect: actions.onStart },
    { label: t("folders.stop_all"), icon: Square, disabled: !able.stop, onSelect: actions.onStop },
    { label: t("folders.rename"), apart: true, icon: Pencil, onSelect: actions.onRename },
    { label: t("folders.color"), icon: Palette, items: [{ label: t("editor.color_none"), icon: CircleOff, checked: !folder.color, onSelect: () => actions.onColor() }, ...colors] },
    { label: t("folders.delete"), apart: true, icon: Trash2, danger: true, onSelect: actions.onDelete },
  ];
}

/** Where profiles can be moved: a new folder, none, or one of those there are. `now`: the folder all of them are in, empty
 * for none; absent when they are in several. */
export function moveItems(t: Translate, folders: Row[], now: string | undefined, onMove: (folder: string | null) => void, onNew: () => void): MenuItem[] {
  return [
    { label: t("folders.new"), icon: FolderPlus, onSelect: onNew },
    { label: t("folders.root"), icon: Inbox, checked: now === "", onSelect: () => onMove(null) },
    ...folders.map(({ name, color }, index) => ({
      label: name, icon: Folder, tint: color && COLOR_MARKS[color], apart: index === 0,
      checked: now !== undefined && now !== "" && folderKey(now) === folderKey(name), onSelect: () => onMove(name),
    })),
  ];
}
