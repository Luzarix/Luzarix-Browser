import * as React from "react";
import { Folder, FolderOpen, MoreHorizontal } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProfileColor } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { IconPlate } from "@/shared/ui/icon-plate";
import { COLOR_MARKS } from "../marks";

/** The plate of a folder, in the folder's own colour when it has one. */
export function FolderPlate({ icon: Icon, color, lit }: { icon: React.ComponentType; color?: ProfileColor; lit?: boolean }) {
  const mark = color && COLOR_MARKS[color];
  return (
    <span style={mark ? ({ "--hue-plate": `color-mix(in oklab, ${mark} 24%, transparent)`, "--hue-ink": mark } as React.CSSProperties) : undefined} className="flex shrink-0">
      <IconPlate className={cn(!lit && !mark && "bg-white/[0.055] text-brand-300 shadow-none")}><Icon /></IconPlate>
    </span>
  );
}

/** The frame of every line of the panel. `over`: dragged profiles are held above it. */
export const LINE = "flex h-10 w-full shrink-0 items-center gap-2.5 rounded-[12px] px-1.5 text-left text-[13px] outline-none";

export interface Drop {
  /** Profiles are being dragged. */
  dragging: boolean;
  /** They are above this folder. */
  over: boolean;
}

interface ItemProps {
  icon: React.ComponentType;
  label: string;
  color?: ProfileColor;
  /** Absent while the list was not read. */
  count?: number;
  active: boolean;
  /** Where dropped profiles go: the folder's name, empty for none; absent: nothing is dropped here. */
  target?: string;
  drop?: Drop;
  onClick: () => void;
}

/** One line of the panel: all profiles, those without a folder, or a folder. */
export function Item({ icon: Icon, label, color, count, active, target, drop, onClick }: ItemProps) {
  const over = target !== undefined && drop?.over;
  return (
    <button type="button" onClick={onClick} aria-current={active} title={label} data-folder={target}
      className={cn(LINE, "cursor-pointer transition-colors duration-100 focus-visible:shadow-glow",
        active ? "lx-lit font-medium text-white shadow-e1" : "text-soft hover:bg-white/[0.055] hover:text-foreground",
        target !== undefined && drop?.dragging && "outline-1 -outline-offset-1 outline-brand-300/35 outline-dashed",
        target === undefined && drop?.dragging && "opacity-45",
        over && "bg-brand-500/35 text-white hover:bg-brand-500/35 outline-2 outline-brand-300 outline-solid")}>
      <FolderPlate icon={Icon} color={color} lit={active || over} />
      <span className="min-w-0 flex-1 truncate">{label}</span>
      {count !== undefined && (
        <span className={cn("min-w-6 rounded-full px-1.5 py-1 text-center text-[11px] leading-none tabular-nums", active || over ? "bg-white/15 text-white" : "bg-white/[0.055] text-text-2",
          target && "group-focus-within/folder:invisible group-hover/folder:invisible group-data-[menu=open]/folder:invisible")}>{count}</span>
      )}
    </button>
  );
}

interface FolderItemProps extends Omit<ItemProps, "icon" | "target"> {
  /** Its menu is open. */
  menu: boolean;
  onMenu: (anchor: DOMRect) => void;
  onRename: () => void;
  onDelete: () => void;
}

/** A folder with its menu: at the end of the line, by a right click or the menu key. F2 renames it, Delete removes it. */
export function FolderItem({ menu, onMenu, onRename, onDelete, ...item }: FolderItemProps) {
  const { t } = useI18n();
  const onKeyDown = (event: React.KeyboardEvent) => {
    if (event.key === "F2") onRename();
    if (event.key === "Delete") onDelete();
  };
  const onContextMenu = (event: React.MouseEvent) => {
    event.preventDefault();
    onMenu(new DOMRect(event.clientX, event.clientY, 0, 0));
  };
  return (
    <div data-testid="folder" data-menu={menu ? "open" : undefined} className="group/folder relative" onKeyDown={onKeyDown} onContextMenu={onContextMenu}>
      <Item {...item} icon={item.active ? FolderOpen : Folder} target={item.label} />
      <button type="button" data-testid="folder-menu" aria-label={t("folders.menu", { name: item.label })} aria-haspopup="menu" title={t("action.more")}
        onClick={(event) => onMenu(event.currentTarget.getBoundingClientRect())}
        className="absolute top-1.5 right-1 grid size-7 cursor-pointer place-items-center rounded-full text-text-2 opacity-0 outline-none transition-colors duration-100 group-focus-within/folder:opacity-100 group-hover/folder:opacity-100 group-data-[menu=open]/folder:opacity-100 hover:bg-white/[0.12] hover:text-foreground focus-visible:shadow-glow">
        <MoreHorizontal className="size-4" />
      </button>
    </div>
  );
}
