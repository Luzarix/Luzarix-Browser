import * as React from "react";
import { Folder, FolderOpen, Inbox, Layers } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProfileRow } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { folderCounts, type FolderChoice } from "./filters";

function same(a: FolderChoice, b: FolderChoice): boolean {
  return a.kind === b.kind && (a.kind !== "folder" || (b.kind === "folder" && a.name === b.name));
}

interface ItemProps {
  icon: React.ComponentType<{ className?: string }>;
  label: string;
  count: number;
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
        "group flex h-10 w-full shrink-0 cursor-pointer items-center gap-2.5 rounded-[12px] border px-1.5 text-left text-[13px] outline-none transition-[background,color,border-color,box-shadow] duration-200 ease-lx focus-visible:shadow-glow",
        active
          ? "border-brand-300/40 bg-[linear-gradient(100deg,rgba(91,140,255,.36),rgba(91,140,255,.1))] font-medium text-white shadow-[inset_0_1px_0_rgba(255,255,255,.14),0_8px_22px_-14px_rgba(91,140,255,1)]"
          : "border-transparent text-text-2 hover:bg-white/[0.08] hover:text-foreground",
      )}
    >
      <span
        className={cn(
          "grid size-7 shrink-0 place-items-center rounded-[9px] transition-[background,color,scale] duration-200 ease-lx group-hover:scale-105",
          active ? "lx-aurora-fill text-white shadow-[inset_0_1px_0_rgba(255,255,255,.35)]" : "bg-white/[0.08] text-brand-300 group-hover:bg-brand-400/25",
        )}
      >
        <Icon className="size-4" />
      </span>
      <span className="min-w-0 flex-1 truncate">{label}</span>
      <span className={cn("min-w-6 rounded-full px-1.5 py-1 text-center text-[11px] leading-none tabular-nums", active ? "bg-white/20 text-white" : "bg-white/[0.07] text-text-2")}>{count}</span>
    </button>
  );
}

/** Folders on the left of the table: all profiles, the ones without a folder, then each folder with its count. */
export function FoldersPanel({ rows, folder, onFolder }: { rows: ProfileRow[]; folder: FolderChoice; onFolder: (folder: FolderChoice) => void }) {
  const { t } = useI18n();
  const { folders, root } = React.useMemo(() => folderCounts(rows), [rows]);
  return (
    <aside className="flex w-[200px] shrink-0 flex-col gap-1 overflow-y-auto border-r border-white/[0.08] bg-white/[0.025] px-2.5 py-4 min-[1200px]:w-[228px]">
      <p className="px-1.5 pb-2 text-[11px] font-semibold tracking-wider text-text-3 uppercase">{t("folders.title")}</p>
      <Item icon={Layers} label={t("folders.all")} count={rows.length} active={folder.kind === "all"} onClick={() => onFolder({ kind: "all" })} />
      <Item icon={Inbox} label={t("folders.root")} count={root} active={folder.kind === "root"} onClick={() => onFolder({ kind: "root" })} />
      {folders.length > 0 && <span className="mx-1.5 my-1.5 h-px shrink-0 bg-white/[0.1]" />}
      {folders.map(({ name, count }) => {
        const choice: FolderChoice = { kind: "folder", name };
        const active = same(folder, choice);
        return <Item key={name} icon={active ? FolderOpen : Folder} label={name} count={count} active={active} onClick={() => onFolder(choice)} />;
      })}
    </aside>
  );
}
