import { MonitorOff } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProfileRow } from "@/shared/api/types";
import { EmptyState } from "@/shared/ui/empty-state";
import type { RowHandlers } from "../row";
import { isActive } from "../store";
import { ScreenCard } from "./screen-card";
import { useThumbs } from "./use-thumbs";

interface ScreensGridProps {
  rows: ProfileRow[];
  handlers: RowHandlers;
  onLive: (row: ProfileRow) => void;
}

function Cards({ rows, handlers, onLive }: ScreensGridProps) {
  const { feed, info } = useThumbs();
  return (
    <div data-testid="screens-grid" className="lx-list h-full overflow-auto p-4">
      <div className="grid grid-cols-[repeat(auto-fill,minmax(250px,1fr))] gap-3">
        {rows.map((row) => (
          <ScreenCard key={row.id} row={row} info={info.get(row.id)} feed={feed} handlers={handlers} onLive={onLive} />
        ))}
      </div>
    </div>
  );
}

/** The running profiles of the filtered list, each with a small live picture of its active page. */
export function ScreensGrid({ rows, handlers, onLive }: ScreensGridProps) {
  const { t } = useI18n();
  const running = rows.filter((row) => isActive(row.status));
  if (running.length === 0) return <EmptyState icon={MonitorOff} title={t("screens.none_title")} text={t("screens.none_text")} />;
  return <Cards rows={running} handlers={handlers} onLive={onLive} />;
}
