import * as React from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import { useI18n } from "@/i18n/i18n";
import type { ProfileRow, ProxyInfo } from "@/shared/api/types";
import { useElementWidth } from "@/shared/lib/hooks";
import { Checkbox } from "@/shared/ui/checkbox";
import { columnsFor, ROW_HEIGHT, type Columns } from "./columns";
import { Row, type RowHandlers } from "./row";
import type { Selection } from "./selection";

interface TableProps {
  rows: ProfileRow[];
  proxies: ReadonlyMap<string, ProxyInfo>;
  selection: Selection;
  handlers: RowHandlers;
  onToggleAll: () => void;
}

function Header({ columns, rows, selection, onToggleAll }: { columns: Columns; rows: ProfileRow[]; selection: Selection; onToggleAll: () => void }) {
  const { t } = useI18n();
  const count = selection.ids.size;
  const titles = [
    t("column.status"),
    t("column.name"),
    t("column.os"),
    t("column.proxy"),
    ...(columns.tags ? [t("column.tags")] : []),
    ...(columns.folder ? [t("column.folder")] : []),
    ...(columns.lastStart ? [t("column.last_start")] : []),
  ];
  return (
    <div
      role="row"
      style={{ gridTemplateColumns: columns.template }}
      className="sticky top-0 z-10 grid h-9 items-center gap-3 border-b border-white/[0.1] bg-surface-2/95 pr-2 backdrop-blur text-[11px] font-semibold tracking-wider text-text-3 uppercase"
    >
      <span className="flex justify-center">
        <Checkbox checked={count > 0 && count === rows.length} mixed={count > 0 && count < rows.length} label={t("action.select")} onToggle={onToggleAll} />
      </span>
      {titles.map((title) => (
        <span key={title} role="columnheader" className="truncate">
          {title}
        </span>
      ))}
      <span />
    </div>
  );
}

/** The profile table: a virtual list, so ten thousand rows scroll as smoothly as ten. */
export function ProfileTable({ rows, proxies, selection, handlers, onToggleAll }: TableProps) {
  const scroller = React.useRef<HTMLDivElement>(null);
  const width = useElementWidth(scroller);
  const columns = React.useMemo(() => columnsFor(width), [width]);
  // eslint-disable-next-line react-hooks/incompatible-library -- the virtualizer is read during render on purpose.
  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => scroller.current,
    estimateSize: () => ROW_HEIGHT,
    overscan: 10,
    getItemKey: (index) => rows[index].id,
  });
  return (
    <div ref={scroller} role="grid" aria-rowcount={rows.length} data-testid="profile-table" className="h-full overflow-auto">
      <Header columns={columns} rows={rows} selection={selection} onToggleAll={onToggleAll} />
      <div role="rowgroup" style={{ height: virtualizer.getTotalSize() }} className="relative">
        {virtualizer.getVirtualItems().map((item) => {
          const row = rows[item.index];
          return (
            <Row
              key={row.id}
              row={row}
              proxy={row.proxy ? proxies.get(row.proxy) : undefined}
              selected={selection.ids.has(row.id)}
              columns={columns}
              top={item.start}
              handlers={handlers}
            />
          );
        })}
      </div>
    </div>
  );
}
