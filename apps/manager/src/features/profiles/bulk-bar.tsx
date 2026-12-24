import { FileOutput, FolderInput, Globe, Play, Puzzle, Square, Trash2, X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { Button } from "@/shared/ui/button";

interface BulkBarProps {
  count: number;
  onStart: () => void;
  onStop: () => void;
  onMove: () => void;
  onProxy: () => void;
  onTransfer: () => void;
  onExtension: () => void;
  onDelete: () => void;
  onClear: () => void;
}

/** Actions for the selected profiles, floating over the bottom of the table while something is selected. */
export function BulkBar({ count, onStart, onStop, onMove, onProxy, onTransfer, onExtension, onDelete, onClear }: BulkBarProps) {
  const { t, tp } = useI18n();
  if (count === 0) return null;
  return (
    <div className="pointer-events-none absolute inset-x-0 bottom-5 z-20 flex justify-center">
      <div role="toolbar" className="lx-surface pointer-events-auto flex animate-rise items-center gap-1.5 rounded-full py-1.5 pr-1.5 pl-4 shadow-e4">
        <span className="pr-2 text-[13px] font-medium tabular-nums">{tp("bulk.selected", count)}</span>
        <Button size="sm" onClick={onStart} title="Space">
          <Play className="fill-current" />
          {t("action.start")}
        </Button>
        <Button size="sm" variant="secondary" onClick={onStop}>
          <Square className="fill-current" />
          {t("action.stop")}
        </Button>
        <Button size="sm" variant="secondary" onClick={onMove}>
          <FolderInput />
          {t("action.move")}
        </Button>
        <Button size="sm" variant="secondary" onClick={onProxy}>
          <Globe />
          {t("action.proxy")}
        </Button>
        <Button size="sm" variant="secondary" onClick={onTransfer}>
          <FileOutput />
          {t("action.transfer")}
        </Button>
        <Button size="icon-sm" variant="secondary" data-testid="bulk-extension" aria-label={t("action.extension")} title={t("action.extension")} onClick={onExtension}>
          <Puzzle />
        </Button>
        <Button size="sm" variant="destructive" onClick={onDelete} title="Delete">
          <Trash2 />
          {t("action.delete")}
        </Button>
        <Button size="icon-sm" variant="ghost" aria-label={t("bulk.clear")} title={`${t("bulk.clear")} (Esc)`} onClick={onClear}>
          <X />
        </Button>
      </div>
    </div>
  );
}
