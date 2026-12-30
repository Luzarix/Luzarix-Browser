import * as React from "react";
import { MoreHorizontal, Pencil } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ThumbInfo } from "@/shared/api/thumbs";
import type { ProfileRow } from "@/shared/api/types";
import { Button } from "@/shared/ui/button";
import { Avatar } from "../avatar";
import { StatusCell } from "../cells";
import type { RowHandlers } from "../row";
import { StartStop } from "../start-stop";
import { WaitingNote } from "../waiting";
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
      className="block aspect-[16/10] w-full cursor-pointer overflow-hidden bg-abyss outline-offset-[-2px] disabled:cursor-default"
    >
      <canvas ref={canvas} data-testid="screen-picture" width={0} height={0} className="size-full object-contain" />
    </button>
  );
}

function Actions({ row, handlers }: Pick<ScreenCardProps, "row" | "handlers">) {
  const { t } = useI18n();
  return (
    <span className="flex shrink-0 items-center gap-0.5">
      <StartStop row={row} onClick={handlers.startStop} />
      <Button variant="ghost" size="icon-sm" aria-label={t("action.edit")} title={t("action.edit")} onClick={() => handlers.open(row.id)}>
        <Pencil />
      </Button>
      <Button variant="ghost" size="icon-sm" aria-label={t("action.more")} onClick={(event) => handlers.menu(row, event.currentTarget.getBoundingClientRect())}>
        <MoreHorizontal />
      </Button>
    </span>
  );
}

/** One running profile: the picture of its active page (a click opens the live view), its name, state and address. */
export const ScreenCard = React.memo(function ScreenCard({ row, info, feed, handlers, onLive }: ScreenCardProps) {
  return (
    <article data-id={row.id} className="lx-panel overflow-hidden rounded-[16px] transition-[border-color] duration-100 hover:border-brand-300/50">
      <Picture row={row} feed={feed} onLive={onLive} />
      <div className="flex items-center gap-2.5 border-t border-white/[0.08] py-2.5 pr-1.5 pl-3">
        <Avatar name={row.name} color={row.color} />
        <div className="min-w-0 flex-1">
          <p className="flex items-center gap-2">
            <span className="truncate text-[13px] font-medium" title={info?.title}>{row.name}</span>
            {/* What a profile waits for is said under its name, which has little room here. */}
            {row.status !== "running" && !row.waiting_for && <span className="ml-2 shrink-0"><StatusCell row={row} /></span>}
          </p>
          <p data-testid="screen-address" className="truncate text-[12px] text-text-3" title={info?.url}>
            {row.waiting_for ? <WaitingNote what={row.waiting_for} /> : info?.url || " "}
          </p>
        </div>
        <Actions row={row} handlers={handlers} />
      </div>
    </article>
  );
});
