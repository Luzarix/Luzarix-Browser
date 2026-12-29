import * as React from "react";
import { MoreHorizontal, Pencil } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProfileRow, ProxyInfo } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { relativeTime } from "@/shared/lib/format";
import { Button } from "@/shared/ui/button";
import { Checkbox } from "@/shared/ui/checkbox";
import { Avatar } from "./avatar";
import { OsCell, ProxyCell, StatusCell, TagsCell, TorCell } from "./cells";
import { ROW_HEIGHT, type Columns } from "./columns";
import { StartStop } from "./start-stop";
import { WaitingNote } from "./waiting";

/** What a row reports; one stable object for every row, so rows re-render only when their own data changes. */
export interface RowHandlers {
  /** Selects the row, or takes it out of the selection; with `range` every row from the last one clicked. */
  pick: (id: string, range: boolean) => void;
  /** Opens the profile's editor. */
  open: (id: string) => void;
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

function NameCell({ row }: { row: ProfileRow }) {
  return (
    <span className="flex min-w-0 items-center gap-3">
      <Avatar name={row.name} color={row.color} />
      <span className="flex min-w-0 flex-1 flex-col">
        <span className="truncate text-[13.5px] leading-[18px] font-medium">{row.name}</span>
        {row.waiting_for && <WaitingNote what={row.waiting_for} />}
      </span>
    </span>
  );
}

function RowActions({ row, handlers }: { row: ProfileRow; handlers: RowHandlers }) {
  const { t } = useI18n();
  return (
    <span className="flex items-center justify-end gap-0.5" onClick={(event) => event.stopPropagation()}>
      <StartStop row={row} onClick={handlers.startStop} />
      <Button variant="ghost" size="icon-sm" aria-label={t("action.edit")} title={t("action.edit")} onClick={() => handlers.open(row.id)}><Pencil /></Button>
      <Button variant="ghost" size="icon-sm" aria-label={t("action.more")} title={t("action.more")} onClick={(event) => handlers.menu(row, event.currentTarget.getBoundingClientRect())}>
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
      onClick={(event) => handlers.pick(row.id, event.shiftKey)}
      onDoubleClick={() => handlers.open(row.id)}
      style={{ transform: `translateY(${top}px)`, height: ROW_HEIGHT, gridTemplateColumns: columns.template, contain: "strict" }}
      className={cn(
        "group absolute inset-x-0 top-0 grid cursor-pointer items-center gap-3 border-b border-white/[0.055] pr-2",
        selected
          ? "bg-brand-500/22 shadow-[inset_3px_0_0_var(--lx-blue-400)]"
          : "hover:bg-brand-400/[0.09]",
      )}
    >
      <span className="flex justify-center">
        <Checkbox checked={selected} label={t("action.select")} onToggle={(event) => handlers.pick(row.id, event.shiftKey)} />
      </span>
      <StatusCell row={row} />
      <NameCell row={row} />
      <OsCell os={row.os} named={columns.osName} />
      <span className="flex min-w-0">{row.tor ? <TorCell tor={row.tor} /> : <ProxyCell id={row.proxy} proxy={proxy} />}</span>
      {columns.tags && <TagsCell tags={row.tags} />}
      {columns.folder && <span className="truncate text-[13px] text-text-2">{row.folder}</span>}
      {columns.lastStart && <span className="truncate text-[12.5px] text-text-2">{started ?? t("time.never")}</span>}
      <RowActions row={row} handlers={handlers} />
    </div>
  );
});
