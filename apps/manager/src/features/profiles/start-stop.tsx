import { Play, Square } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProfileRow } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { Button } from "@/shared/ui/button";

/** Starts the profile, or stops the running one: blue to start, red to stop. */
export function StartStop({ row, onClick }: { row: ProfileRow; onClick: (row: ProfileRow) => void }) {
  const { t } = useI18n();
  const running = row.status === "running" || row.status === "starting";
  const label = running ? t("action.stop") : t("action.start");
  return (
    <Button variant="ghost" size="icon-sm" aria-label={label} title={label} disabled={row.status === "stopping" || (row.transferred && !running)} onClick={() => onClick(row)}
      className={cn("[&_svg]:size-3.5", running ? "bg-danger/14 text-danger hover:bg-danger hover:text-ink" : "bg-brand-400/18 text-brand-200 hover:bg-brand-500 hover:text-white")}>
      {running ? <Square className="fill-current" /> : <Play className="fill-current" />}
    </Button>
  );
}
