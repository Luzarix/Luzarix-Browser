import * as React from "react";
import { Folder, FolderOpen, Inbox, Layers } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProfileRow } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { Caption } from "@/shared/ui/card";
import { IconPlate } from "@/shared/ui/icon-plate";
import { folderCounts, type FolderChoice } from "./filters";

function same(a: FolderChoice, b: FolderChoice): boolean {
  return a.kind === b.kind && (a.kind !== "folder" || (b.kind === "folder" && a.name === b.name));
}

interface ItemProps {
  icon: React.ComponentType;
  label: string;
  /** Absent while the list was not read. */
  count?: number;
  active: boolean;
  onClick: () => void;
}

function Item({ icon: Icon, label, count, active, onClick }: ItemProps) {
  return (
    <button
      type="button"
      onClick={onClick}
      aria-current={active}
      className={cn(
        "flex h-10 w-full shrink-0 cursor-pointer items-center gap-2.5 rounded-[12px] px-1.5 text-left text-[13px] outline-none transition-colors duration-100 focus-visible:shadow-glow",
        active ? "lx-lit font-medium text-white shadow-e1" : "text-soft hover:bg-white/[0.055] hover:text-foreground",
      )}
    >
      <IconPlate className={cn(!active && "bg-white/[0.055] text-brand-300 shadow-none")}><Icon /></IconPlate>
      <span className="min-w-0 flex-1 truncate">{label}</span>
      {count !== undefined && <span className={cn("min-w-6 rounded-full px-1.5 py-1 text-center text-[11px] leading-none tabular-nums", active ? "bg-white/15 text-white" : "bg-white/[0.055] text-text-2")}>{count}</span>}
    </button>
  );
}

interface FoldersPanelProps {
  rows: ProfileRow[];
  /** Whether the list was read, so that its counts are true. */
  read: boolean;
  folder: FolderChoice;
  onFolder: (folder: FolderChoice) => void;
}

/** Folders on the left of the table: all profiles, the ones without a folder, then each folder with its count. */
export function FoldersPanel({ rows, read, folder, onFolder }: FoldersPanelProps) {
  const { t } = useI18n();
  const { folders, root } = React.useMemo(() => folderCounts(rows), [rows]);
  return (
    <aside className="flex w-[200px] shrink-0 flex-col gap-1 overflow-y-auto border-r border-white/[0.07] bg-ink/20 px-2.5 py-4 min-[1200px]:w-[228px]">
      <Caption className="px-1.5 pb-2">{t("folders.title")}</Caption>
      <Item icon={Layers} label={t("folders.all")} count={read ? rows.length : undefined} active={folder.kind === "all"} onClick={() => onFolder({ kind: "all" })} />
      <Item icon={Inbox} label={t("folders.root")} count={read ? root : undefined} active={folder.kind === "root"} onClick={() => onFolder({ kind: "root" })} />
      {folders.length > 0 && <span className="mx-1.5 my-1.5 h-px shrink-0 bg-white/[0.07]" />}
      {folders.map(({ name, count }) => {
        const choice: FolderChoice = { kind: "folder", name };
        const active = same(folder, choice);
        return <Item key={name} icon={active ? FolderOpen : Folder} label={name} count={count} active={active} onClick={() => onFolder(choice)} />;
      })}
    </aside>
  );
}
