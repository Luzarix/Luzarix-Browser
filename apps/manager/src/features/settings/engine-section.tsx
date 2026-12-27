import { Compass } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { EngineInfo } from "@/shared/api/engine-types";
import type { ServiceSettings } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { Card } from "@/shared/ui/card";
import { Field, Line } from "@/shared/ui/input";
import { Segmented } from "@/shared/ui/segmented";
import { Select } from "@/shared/ui/select";
import { SwitchRow } from "@/shared/ui/switch-row";
import { engineLines } from "./engine-reach";
import type { Change } from "./sections";
import { useEngines } from "./use-engines";
import type { EngineComponents } from "./use-settings";

/** The installed engines: which profiles each one is for now, or that it was withdrawn and why. */
function EngineList({ engines }: { engines: EngineInfo[] }) {
  const { t, language } = useI18n();
  return (
    <Line label={t("settings.engines")}>
      <ul data-testid="engine-list" className="lx-well flex flex-col divide-y divide-white/[0.07] rounded-[12px] px-3.5">
        {engineLines(t, engines, language).map((line) => (
          <li key={line.key} className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 py-2.5">
            <span className="font-mono text-[12.5px]">{line.name}</span>
            <span className={cn("text-[12.5px]", line.withdrawn ? "text-warning" : "text-text-2")}>{line.text}</span>
            {line.reason && <span className="w-full text-[12px] text-text-3">{line.reason}</span>}
          </li>
        ))}
      </ul>
    </Line>
  );
}

/** The engine: its updates, how a new one reaches the profiles, the installed ones, and Google's components in it. `round`
 * grows when the settings are saved: the list says what they mean by then. */
export function EngineSection({ draft, change, versions, components, round }: {
  draft: ServiceSettings; change: Change; versions: string[]; components: EngineComponents; round: number;
}) {
  const { t } = useI18n();
  const engines = useEngines(round);
  const { widevine, packs } = components;
  const options = [{ value: "latest", label: t("settings.engine_latest") }, { value: "dev", label: t("settings.engine_dev") },
    ...versions.map((version) => ({ value: version, label: version }))];
  return (
    <Card lit icon={Compass} title={t("settings.engine")}>
      <Field label={t("settings.engine_updates")} hint={t(`settings.updates_${draft.engine_updates}`)}>
        <Segmented value={draft.engine_updates} onChange={(mode) => change((d) => ({ ...d, engine_updates: mode }))}
          options={(["auto", "notify", "off"] as const).map((mode) => ({ value: mode, label: t(`settings.updates_label_${mode}`) }))} />
      </Field>
      <Field label={t("settings.engine_pace")} hint={t(`settings.pace_${draft.engine_pace}`)}>
        <Segmented testId="engine-pace" value={draft.engine_pace} onChange={(pace) => change((d) => ({ ...d, engine_pace: pace }))}
          options={(["step_by_step", "at_once"] as const).map((pace) => ({ value: pace, label: t(`settings.pace_label_${pace}`) }))} />
      </Field>
      {engines.length > 0 && <EngineList engines={engines} />}
      <Field label={t("settings.default_engine")} hint={t("settings.default_engine_hint")}>
        <Select value={draft.default_engine} choices={options} onChange={(engine) => change((d) => ({ ...d, default_engine: engine }))} />
      </Field>
      <SwitchRow testId="widevine-switch" label={t("settings.widevine")} checked={draft.widevine} onChange={(on) => change((d) => ({ ...d, widevine: on }))}
        hint={`${t("settings.widevine_hint")} ${widevine ? t("settings.widevine_version", { version: widevine }) : t("settings.widevine_none")}`} />
      <SwitchRow testId="translation-switch" label={t("settings.translation")} checked={draft.translation_models}
        onChange={(on) => change((d) => ({ ...d, translation_models: on }))}
        hint={`${t("settings.translation_hint")} ${packs.length ? t("settings.translation_packs", { packs: packs.map((pack) => pack.replace("_", "–")).join(", ") }) : t("settings.translation_none")}`} />
    </Card>
  );
}
