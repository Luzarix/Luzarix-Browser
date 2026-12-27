import type { I18n } from "@/i18n/i18n";
import type { EngineInfo } from "@/shared/api/engine-types";
import { dayAndMonth } from "@/shared/lib/format";

/** What the list says about one engine. */
export interface EngineLine {
  key: string;
  /** Its version; a repair names its build too. */
  name: string;
  /** Which profiles it is for now. */
  text: string;
  withdrawn: boolean;
  /** Why it was withdrawn, as the release says it (English). */
  reason?: string;
}

function nameOf({ version, build }: EngineInfo): string {
  return build && build > 1 ? `${version}-lb${build}` : version;
}

/** Which profiles an engine is for, when newer ones have `reached` that share of them. */
function reachText(t: I18n["t"], { withdrawn, rollout }: EngineInfo, reached: number, language: string): string {
  if (withdrawn) return t("settings.engine_withdrawn");
  if (!rollout) return t("settings.engine_dev");
  if (reached === 100) return t("settings.engine_spare");
  if (rollout.percent === 100) return t(reached > 0 ? "settings.engine_others" : "settings.engine_everybody");
  return t("settings.engine_reaches", { percent: rollout.percent, date: dayAndMonth(rollout.everybody_at ?? "", language) });
}

/** One line for each of the installed `engines` (newest first). */
export function engineLines(t: I18n["t"], engines: EngineInfo[], language: string): EngineLine[] {
  return engines.map((engine, index) => {
    const reached = Math.max(0, ...engines.slice(0, index).map((newer) => newer.rollout?.percent ?? 0));
    return {
      key: `${engine.channel}-${engine.version}-${engine.build ?? 0}`,
      name: nameOf(engine),
      text: reachText(t, engine, reached, language),
      withdrawn: !!engine.withdrawn,
      reason: engine.withdrawn?.reason,
    };
  });
}
