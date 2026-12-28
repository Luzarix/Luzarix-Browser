import { useI18n } from "@/i18n/i18n";
import { installPercent } from "@/shared/lib/engine-view";
import { useEngineInstall } from "@/shared/lib/use-engine-install";

/** Under the name of a profile that waits for the engine: it opens by itself, and how far the engine is. In a narrow
 * place only the engine and its percent: the status beside it says that the profile waits. */
export function WaitingNote() {
  const { t } = useI18n();
  const { state } = useEngineInstall();
  const percent = state?.stage === "downloading" ? installPercent(state) : null;
  const form = percent === null ? "" : "_percent";
  return (
    <span data-testid="waiting-note" title={t("status.waiting_hint")} className="@container block text-[11.5px] leading-[15px] text-warning tabular-nums">
      <span className="hidden truncate @min-[170px]:block">{t(`status.waiting_engine${form}`, { percent: percent ?? 0 })}</span>
      <span className="block truncate @min-[170px]:hidden">{t(`status.waiting_short${form}`, { percent: percent ?? 0 })}</span>
    </span>
  );
}
