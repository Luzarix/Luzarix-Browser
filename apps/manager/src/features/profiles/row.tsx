import * as React from "react";
import { MoreHorizontal, Play, Square } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProfileRow, ProxyInfo } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { relativeTime } from "@/shared/lib/format";
import { Button } from "@/shared/ui/button";
import { Checkbox } from "@/shared/ui/checkbox";
import { OsCell, ProxyChip, StatusCell, TagsCell } from "./cells";
import { ROW_HEIGHT, type Columns } from "./columns";

/** What a row reports; one stable object for every row, so rows re-render only when their own data changes. */
export interface RowHandlers {
  click: (id: string, event: React.MouseEvent) => void;
  /** Opens the profile's editor. */
  open: (id: string) => void;
  toggle: (id: string) => void;
  startStop: (row: ProfileRow) => void;
  /** Opens the row's menu under the button that was pressed. */
  menu: (row: ProfileRow, anchor: DOMRect) => void;
}

interface RowProps {
  row: ProfileRow;
  proxy?: ProxyInfo;
  selected: boolean;
  columns: Columns;
  top: number;
  handlers: RowHandlers;
}

/** Colour marks of profiles (`ProfileColor`). */
const MARKS: Record<NonNullable<ProfileRow["color"]>, string> = {
  gray: "#8a94ad",
  red: "#ff5c6b",
  orange: "#ff9a3c",
  yellow: "#f5c83c",
  green: "#2ed8a7",
  teal: "#35d0e6",
  blue: "#5b8cff",
  purple: "#9a85ff",
  pink: "#ff7ac8",
};

function NameCell({ row }: { row: ProfileRow }) {
  return (
    <span className="flex min-w-0 items-center gap-2">
      {row.color && <span style={{ background: MARKS[row.color] }} className="size-2 shrink-0 rounded-full" />}
      <span className="truncate text-[13px] font-medium text-foreground">{row.name}</span>
    </span>
  );
}

function RowActions({ row, handlers }: { row: ProfileRow; handlers: RowHandlers }) {
  const { t } = useI18n();
  const running = row.status === "running" || row.status === "starting";
  const busy = row.status === "starting" || row.status === "stopping";
  return (
    <span className="flex items-center justify-end gap-0.5" onClick={(event) => event.stopPropagation()}>
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={running ? t("action.stop") : t("action.start")}
        title={running ? t("action.stop") : t("action.start")}
        disabled={(busy && row.status !== "starting") || (row.transferred && !running)}
        onClick={() => handlers.startStop(row)}
        className={cn(running ? "text-text-2 hover:text-danger" : "text-brand-300 hover:text-brand-200")}
      >
        {running ? <Square className="fill-current" /> : <Play className="fill-current" />}
      </Button>
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={t("action.more")}
        className="text-text-3"
        onClick={(event) => handlers.menu(row, event.currentTarget.getBoundingClientRect())}
      >
        <MoreHorizontal />
      </Button>
    </span>
  );
}

/** One profile of the table, placed by the virtual list. */
export const Row = React.memo(function Row({ row, proxy, selected, columns, top, handlers }: RowProps) {
  const { t, language } = useI18n();
  const started = row.last_started_at ? relativeTime(row.last_started_at, language) : null;
  return (
    <div
      role="row"
      aria-selected={selected}
      data-id={row.id}
      data-status={row.status}
      onClick={(event) => handlers.click(row.id, event)}
      onDoubleClick={() => handlers.open(row.id)}
      style={{ transform: `translateY(${top}px)`, height: ROW_HEIGHT, gridTemplateColumns: columns.template, contain: "strict" }}
      className={cn(
        "absolute inset-x-0 top-0 grid items-center gap-3 border-b border-white/[0.04] pr-2 transition-colors duration-150",
        selected ? "bg-brand-500/[0.11] shadow-[inset_2px_0_0_var(--lx-blue-400)]" : "hover:bg-white/[0.025]",
      )}
    >
      <span className="flex justify-center">
        <Checkbox checked={selected} label={t("action.select")} onToggle={() => handlers.toggle(row.id)} />
      </span>
      <StatusCell row={row} />
      <NameCell row={row} />
      <OsCell os={row.os} />
      <span className="min-w-0"><ProxyChip id={row.proxy} proxy={proxy} /></span>
      {columns.tags && <TagsCell tags={row.tags} />}
      {columns.folder && <span className="truncate text-[13px] text-text-2">{row.folder}</span>}
      {columns.lastStart && <span className="truncate text-[12px] text-text-3">{started ?? t("time.never")}</span>}
      <RowActions row={row} handlers={handlers} />
    </div>
  );
});
