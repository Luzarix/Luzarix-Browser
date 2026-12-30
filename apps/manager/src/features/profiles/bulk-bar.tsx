import * as React from "react";
import { FileOutput, FolderInput, Globe, Play, Puzzle, Square, Trash2, X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { Button } from "@/shared/ui/button";

interface BulkBarProps {
  count: number;
  /** How many profiles the table shows. */
  shown: number;
  onAll: () => void;
  onStart: () => void;
  onStop: () => void;
  /** Asks where the selected profiles go: a menu at the button. */
  onMove: (anchor: DOMRect) => void;
  onRoute: () => void;
  onTransfer: () => void;
  onExtension: () => void;
  onDelete: () => void;
  onClear: () => void;
}

/** An action whose name stands beside its icon only where the bar has room for all the names. */
function Action({ icon: Icon, label, danger, testId, keys, onClick }: {
  icon: React.ComponentType; label: string; danger?: boolean; testId?: string; keys?: string; onClick: (event: React.MouseEvent<HTMLButtonElement>) => void;
}) {
  return (
    <Button size="sm" variant={danger ? "destructive" : "secondary"} data-testid={testId} aria-label={label} title={keys ? `${label} (${keys})` : label} onClick={onClick}
      className="w-8 px-0 @min-[1120px]:w-auto @min-[1120px]:px-3.5">
      <Icon />
      <span className="hidden @min-[1120px]:inline">{label}</span>
    </Button>
  );
}

function Chosen({ count, shown, onAll }: Pick<BulkBarProps, "count" | "shown" | "onAll">) {
  const { t, tp } = useI18n();
  return (
    <>
      <span className="text-[13px] font-semibold whitespace-nowrap tabular-nums">{tp("bulk.selected", count)}</span>
      {count < shown ? (
        <button type="button" data-testid="bulk-all" onClick={onAll} title="Ctrl+A"
          className="mr-1 cursor-pointer rounded-full px-2 py-1 text-[12px] whitespace-nowrap font-medium text-brand-200 outline-none transition-colors duration-100 hover:bg-white/[0.09] hover:text-white focus-visible:shadow-glow">
          {t("bulk.all", { count: shown })}
        </button>
      ) : <span className="w-1.5" />}
    </>
  );
}

/** Actions for the selected profiles, floating over the bottom of the table while something is selected. */
export function BulkBar({ count, shown, onAll, onStart, onStop, onMove, onRoute, onTransfer, onExtension, onDelete, onClear }: BulkBarProps) {
  const { t } = useI18n();
  if (count === 0) return null;
  return (
    <div data-bar="selection" className="@container pointer-events-none absolute inset-x-0 bottom-5 z-20 flex justify-center px-3">
      <div role="toolbar" className="pointer-events-auto flex animate-rise items-center gap-1.5 rounded-full border border-brand-300/35 bg-[linear-gradient(180deg,#2a3c72,#1f2d56)] py-1.5 pr-1.5 pl-4 shadow-e4">
        <Chosen count={count} shown={shown} onAll={onAll} />
        <Button size="sm" onClick={onStart} title="Space"><Play className="fill-current" />{t("action.start")}</Button>
        <Button size="sm" variant="secondary" aria-label={t("action.stop")} title={t("action.stop")} onClick={onStop}>
          <Square className="fill-current" /><span className="hidden @min-[720px]:inline">{t("action.stop")}</span>
        </Button>
        <Action icon={FolderInput} label={t("action.move")} testId="bulk-move" onClick={(event) => onMove(event.currentTarget.getBoundingClientRect())} />
        <Action icon={Globe} label={t("action.route")} testId="bulk-route" onClick={onRoute} />
        <Action icon={Puzzle} label={t("action.extension")} testId="bulk-extension" onClick={onExtension} />
        <Action icon={FileOutput} label={t("action.transfer")} onClick={onTransfer} />
        <Action icon={Trash2} label={t("action.delete")} keys="Delete" danger onClick={onDelete} />
        <Button size="icon-sm" variant="ghost" aria-label={t("bulk.clear")} title={`${t("bulk.clear")} (Esc)`} onClick={onClear}><X /></Button>
      </div>
    </div>
  );
}
