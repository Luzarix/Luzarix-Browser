import * as React from "react";
import { Folder, FolderOpen, Inbox, Layers } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProfileRow } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { folderCounts, type FolderChoice } from "./filters";

function same(a: FolderChoice, b: FolderChoice): boolean {
  return a.kind === b.kind && (a.kind !== "folder" || (b.kind === "folder" && a.name === b.name));
}

function Item({
  icon: Icon,
  label,
  count,
  active,
  onClick,
}: {
  icon: React.ComponentType<{ className?: string }>;
  label: string;
  count: number;
  active: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      aria-current={active}
      className={cn(
        "flex h-8 w-full items-center gap-2.5 rounded-[10px] px-2.5 text-left text-[13px] transition-[background,color,box-shadow] duration-200 ease-lx",
        active
          ? "bg-white/[0.07] text-foreground shadow-[inset_0_1px_0_rgba(255,255,255,.05),0_0_22px_-10px_rgba(91,140,255,.8)]"
          : "text-text-2 hover:bg-white/[0.04] hover:text-foreground",
      )}
    >
      <Icon className={cn("size-4 shrink-0", active && "text-brand-300")} />
      <span className="min-w-0 flex-1 truncate">{label}</span>
      <span className="text-[11px] text-text-3 tabular-nums">{count}</span>
    </button>
  );
}

/** Folders on the left of the table: all profiles, the ones without a folder, then each folder with its count. */
export function FoldersPanel({ rows, folder, onFolder }: { rows: ProfileRow[]; folder: FolderChoice; onFolder: (folder: FolderChoice) => void }) {
  const { t } = useI18n();
  const { folders, root } = React.useMemo(() => folderCounts(rows), [rows]);
  return (
    <aside className="flex w-[216px] shrink-0 flex-col gap-0.5 overflow-y-auto border-r border-white/[0.05] px-2.5 py-4">
      <p className="px-2.5 pb-2 text-[11px] font-semibold tracking-wider text-text-3 uppercase">{t("folders.title")}</p>
      <Item icon={Layers} label={t("folders.all")} count={rows.length} active={folder.kind === "all"} onClick={() => onFolder({ kind: "all" })} />
      <Item icon={Inbox} label={t("folders.root")} count={root} active={folder.kind === "root"} onClick={() => onFolder({ kind: "root" })} />
      {folders.length > 0 && <span className="mx-2.5 my-2 h-px bg-white/[0.06]" />}
      {folders.map(({ name, count }) => {
        const choice: FolderChoice = { kind: "folder", name };
        const active = same(folder, choice);
        return <Item key={name} icon={active ? FolderOpen : Folder} label={name} count={count} active={active} onClick={() => onFolder(choice)} />;
      })}
    </aside>
  );
}
