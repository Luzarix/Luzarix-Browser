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
import { COLOR_MARKS } from "./marks";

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

/** The profile's first letter on a tile of its colour mark, then its name. */
function NameCell({ row }: { row: ProfileRow }) {
  const color = row.color ? COLOR_MARKS[row.color] : "var(--lx-blue-300)";
  const tile = {
    color,
    background: `color-mix(in oklab, ${color} 24%, transparent)`,
    borderColor: `color-mix(in oklab, ${color} 50%, transparent)`,
  };
  return (
    <span className="flex min-w-0 items-center gap-2.5">
      <span aria-hidden style={tile} className="grid size-7 shrink-0 place-items-center rounded-[9px] border text-[12px] font-bold uppercase">{[...row.name][0]}</span>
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
        className={cn(
          "size-7 [&_svg]:size-3.5",
          running
            ? "bg-danger/16 text-danger hover:bg-danger hover:text-white hover:shadow-[0_6px_18px_-6px_rgba(255,92,107,.95)]"
            : "bg-brand-400/22 text-brand-200 hover:bg-brand-400 hover:text-white hover:shadow-[0_6px_18px_-6px_rgba(91,140,255,1)]",
        )}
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
      onClick={(event) => handlers.pick(row.id, event.shiftKey)}
      onDoubleClick={() => handlers.open(row.id)}
      style={{ transform: `translateY(${top}px)`, height: ROW_HEIGHT, gridTemplateColumns: columns.template, contain: "strict" }}
      className={cn(
        "group absolute inset-x-0 top-0 grid cursor-pointer items-center gap-3 border-b border-white/[0.06] pr-2 transition-[background,box-shadow] duration-150",
        selected
          ? "bg-[linear-gradient(90deg,rgba(91,140,255,.34),rgba(91,140,255,.14))] shadow-[inset_3px_0_0_var(--lx-blue-300)]"
          : "hover:bg-[linear-gradient(90deg,rgba(91,140,255,.2),rgba(91,140,255,.05))] hover:shadow-[inset_3px_0_0_rgba(143,176,255,.45)]",
        !selected && row.status === "running" && "bg-[linear-gradient(90deg,rgba(46,216,167,.13),transparent_42%)]",
      )}
    >
      <span className="flex justify-center">
        <Checkbox checked={selected} label={t("action.select")} onToggle={(event) => handlers.pick(row.id, event.shiftKey)} />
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
