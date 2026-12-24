import * as React from "react";
import { MoreHorizontal, SlidersHorizontal, Square } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ThumbInfo } from "@/shared/api/thumbs";
import type { ProfileRow } from "@/shared/api/types";
import { Button } from "@/shared/ui/button";
import { StatusCell } from "../cells";
import { COLOR_MARKS } from "../marks";
import type { RowHandlers } from "../row";
import type { Feed } from "./feed";

interface ScreenCardProps {
  row: ProfileRow;
  info?: ThumbInfo;
  feed: Feed;
  handlers: RowHandlers;
  onLive: (row: ProfileRow) => void;
}

function Picture({ row, feed, onLive }: Pick<ScreenCardProps, "row" | "feed" | "onLive">) {
  const { t } = useI18n();
  const canvas = React.useRef<HTMLCanvasElement>(null);
  React.useEffect(() => (canvas.current ? feed.add(row.id, canvas.current) : undefined), [feed, row.id]);
  return (
    <button
      type="button"
      aria-label={`${t("action.live")}: ${row.name}`}
      title={t("action.live")}
      disabled={row.status !== "running"}
      onClick={() => onLive(row)}
      className="block aspect-[16/10] w-full overflow-hidden bg-black/60 outline-offset-[-2px]"
    >
      <canvas ref={canvas} data-testid="screen-picture" width={0} height={0} className="size-full object-contain" />
    </button>
  );
}

function Actions({ row, handlers }: Pick<ScreenCardProps, "row" | "handlers">) {
  const { t } = useI18n();
  return (
    <span className="flex shrink-0 items-center gap-0.5">
      <Button variant="ghost" size="icon-sm" aria-label={t("action.stop")} title={t("action.stop")} disabled={row.status === "stopping"} onClick={() => handlers.startStop(row)} className="text-text-2 hover:text-danger">
        <Square className="fill-current" />
      </Button>
      <Button variant="ghost" size="icon-sm" aria-label={t("action.edit")} title={t("action.edit")} className="text-text-3" onClick={() => handlers.open(row.id)}>
        <SlidersHorizontal />
      </Button>
      <Button variant="ghost" size="icon-sm" aria-label={t("action.more")} className="text-text-3" onClick={(event) => handlers.menu(row, event.currentTarget.getBoundingClientRect())}>
        <MoreHorizontal />
      </Button>
    </span>
  );
}

/** One running profile: the picture of its active page (a click opens the live view), its name, state and address. */
export const ScreenCard = React.memo(function ScreenCard({ row, info, feed, handlers, onLive }: ScreenCardProps) {
  return (
    <article data-id={row.id} className="overflow-hidden rounded-[14px] border border-white/[0.07] bg-surface-1/80 transition-colors duration-100 hover:border-brand-400/40">
      <Picture row={row} feed={feed} onLive={onLive} />
      <div className="flex items-center gap-2 border-t border-white/[0.05] py-2 pr-1.5 pl-3">
        <div className="min-w-0 flex-1">
          <p className="flex items-center gap-2">
            {row.color && <span style={{ background: COLOR_MARKS[row.color] }} className="size-2 shrink-0 rounded-full" />}
            <span className="truncate text-[13px] font-medium" title={info?.title}>{row.name}</span>
            <StatusCell row={row} />
          </p>
          <p data-testid="screen-address" className="truncate text-[12px] text-text-3" title={info?.url}>
            {info?.url || " "}
          </p>
        </div>
        <Actions row={row} handlers={handlers} />
      </div>
    </article>
  );
});
