import { useI18n } from "@/i18n/i18n";
import { installPercent } from "@/shared/lib/engine-view";
import { useEngineInstall } from "@/shared/lib/use-engine-install";

/** Under the name of a profile that waits for the engine: it opens by itself, and how far the engine is. */
export function WaitingNote() {
  const { t } = useI18n();
  const { state } = useEngineInstall();
  const percent = state?.stage === "downloading" ? installPercent(state) : null;
  const text = percent === null ? t("status.waiting_engine") : t("status.waiting_engine_percent", { percent });
  return <span data-testid="waiting-note" title={t("status.waiting_hint")} className="truncate text-[11.5px] leading-[15px] text-warning tabular-nums">{text}</span>;
}
