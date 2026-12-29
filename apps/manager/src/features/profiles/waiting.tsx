import { useI18n } from "@/i18n/i18n";
import type { ProfileRow } from "@/shared/api/types";
import { installPercent } from "@/shared/lib/engine-view";
import { useEngineInstall } from "@/shared/lib/use-engine-install";
import { useTor } from "@/shared/lib/use-tor";

interface NoteProps {
  what: "engine" | "tor";
  percent: number | null;
  hint: string;
}

/** In a narrow place only what is waited for and its percent: the status beside it says that the profile waits. */
function Note({ what, percent, hint }: NoteProps) {
  const { t } = useI18n();
  const form = percent === null ? "" : "_percent";
  return (
    <span data-testid="waiting-note" title={hint} className="@container block text-[11.5px] leading-[15px] text-warning tabular-nums">
      <span className="hidden truncate @min-[170px]:block">{t(`status.waiting_${what}${form}`, { percent: percent ?? 0 })}</span>
      <span className="block truncate @min-[170px]:hidden">{t(`status.waiting_${what}_short${form}`, { percent: percent ?? 0 })}</span>
    </span>
  );
}

function EngineNote() {
  const { t } = useI18n();
  const { state } = useEngineInstall();
  return <Note what="engine" percent={state?.stage === "downloading" ? installPercent(state) : null} hint={t("status.waiting_engine_hint")} />;
}

function TorNote() {
  const { t } = useI18n();
  const state = useTor();
  if (state?.problem) {
    const problem = t(`tor.problem.${state.problem}`);
    return <span data-testid="waiting-note" title={`${problem} ${t("status.waiting_tor_hint")}`} className="block truncate text-[11.5px] leading-[15px] text-warning">{problem}</span>;
  }
  return <Note what="tor" percent={state?.stage === "connecting" ? state.percent : null} hint={t("status.waiting_tor_hint")} />;
}

/** Under the name of a profile that waits for the engine or for Tor: it opens by itself, and how far that is. */
export function WaitingNote({ what }: { what: NonNullable<ProfileRow["waiting_for"]> }) {
  return what === "tor" ? <TorNote /> : <EngineNote />;
}
