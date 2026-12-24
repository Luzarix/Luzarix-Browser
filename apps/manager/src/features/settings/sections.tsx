import { Activity, Compass } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ServiceSettings } from "@/shared/api/types";
import { Card } from "@/shared/ui/card";
import { Field } from "@/shared/ui/input";
import { NumberInput } from "@/shared/ui/number-input";
import { Segmented } from "@/shared/ui/segmented";
import { Select } from "@/shared/ui/select";
import { SwitchRow } from "@/shared/ui/switch-row";
import type { EngineComponents } from "./use-settings";

export type Change = (update: (draft: ServiceSettings) => ServiceSettings) => void;

/** A whole number within limits, with its name and what it means. */
export function NumberField({ label, hint, value, min, max, onChange }: {
  label: string; hint?: string; value: number; min: number; max: number; onChange: (value: number) => void;
}) {
  return (
    <Field label={label} hint={hint}>
      <NumberInput value={value} min={min} max={max} onChange={onChange} className="w-40" />
    </Field>
  );
}

export function EngineSection({ draft, change, engines, components }: {
  draft: ServiceSettings; change: Change; engines: string[]; components: EngineComponents;
}) {
  const { t } = useI18n();
  const { widevine, packs } = components;
  const options = [{ value: "latest", label: t("settings.engine_latest") }, { value: "dev", label: t("settings.engine_dev") },
    ...engines.map((version) => ({ value: version, label: version }))];
  return (
    <Card hue="brand" icon={Compass} title={t("settings.engine")}>
      <Field label={t("settings.engine_updates")} hint={t(`settings.updates_${draft.engine_updates}`)}>
        <Segmented value={draft.engine_updates} onChange={(mode) => change((d) => ({ ...d, engine_updates: mode }))}
          options={(["auto", "notify", "off"] as const).map((mode) => ({ value: mode, label: t(`settings.updates_label_${mode}`) }))} />
      </Field>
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

export function ProcessSection({ draft, change }: { draft: ServiceSettings; change: Change }) {
  const { t } = useI18n();
  return (
    <Card hue="success" icon={Activity} title={t("settings.processes")}>
      <NumberField label={t("settings.idle_exit")} hint={t("settings.idle_exit_hint")} value={draft.idle_exit_minutes} min={0} max={1440}
        onChange={(idle_exit_minutes) => change((d) => ({ ...d, idle_exit_minutes }))} />
    </Card>
  );
}
