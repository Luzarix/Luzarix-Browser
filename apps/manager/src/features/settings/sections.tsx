import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import type { ServiceSettings } from "@/shared/api/types";
import { Field, Input } from "@/shared/ui/input";
import { Segmented } from "@/shared/ui/segmented";
import { Select } from "@/shared/ui/select";
import { Switch } from "@/shared/ui/switch";
import type { EngineComponents } from "./use-settings";

export type Change = (update: (draft: ServiceSettings) => ServiceSettings) => void;

export function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="lx-surface flex flex-col gap-4 rounded-[14px] p-5">
      <h2 className="text-[11px] font-semibold tracking-wider text-text-3 uppercase">{title}</h2>
      {children}
    </section>
  );
}

export function SwitchRow({ label, hint, checked, onChange, testId }: {
  label: string; hint: string; checked: boolean; onChange: (on: boolean) => void; testId?: string;
}) {
  return (
    <div className="flex items-start justify-between gap-4">
      <div className="flex flex-col gap-0.5">
        <span className="text-[13px]">{label}</span>
        <span className="text-[12px] text-text-3">{hint}</span>
      </div>
      <Switch data-testid={testId} checked={checked} onCheckedChange={onChange} />
    </div>
  );
}

/** A number box that keeps what is typed and takes it when it is a whole number within the limits. */
export function NumberField({ label, hint, value, min, max, onChange }: {
  label: string; hint?: string; value: number; min: number; max: number; onChange: (value: number) => void;
}) {
  return (
    <Field label={label} hint={hint}>
      <Input type="number" min={min} max={max} defaultValue={value} className="w-40"
        onBlur={(event) => {
          const number = Number(event.target.value);
          if (Number.isInteger(number) && number >= min && number <= max) onChange(number);
          else event.target.value = String(value);
        }} />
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
    <Section title={t("settings.engine")}>
      <Field label={t("settings.engine_updates")} hint={t(`settings.updates_${draft.engine_updates}`)}>
        <Segmented value={draft.engine_updates} onChange={(mode) => change((d) => ({ ...d, engine_updates: mode }))}
          options={(["auto", "notify", "off"] as const).map((mode) => ({ value: mode, label: t(`settings.updates_label_${mode}`) }))} />
      </Field>
      <Field label={t("settings.default_engine")} hint={t("settings.default_engine_hint")}>
        <Select value={draft.default_engine} onChange={(event) => change((d) => ({ ...d, default_engine: event.target.value }))}>
          {options.map((option) => <option key={option.value} value={option.value}>{option.label}</option>)}
        </Select>
      </Field>
      <SwitchRow testId="widevine-switch" label={t("settings.widevine")} checked={draft.widevine} onChange={(on) => change((d) => ({ ...d, widevine: on }))}
        hint={`${t("settings.widevine_hint")} ${widevine ? t("settings.widevine_version", { version: widevine }) : t("settings.widevine_none")}`} />
      <SwitchRow testId="translation-switch" label={t("settings.translation")} checked={draft.translation_models}
        onChange={(on) => change((d) => ({ ...d, translation_models: on }))}
        hint={`${t("settings.translation_hint")} ${packs.length ? t("settings.translation_packs", { packs: packs.map((pack) => pack.replace("_", "–")).join(", ") }) : t("settings.translation_none")}`} />
    </Section>
  );
}

export function ProcessSection({ draft, change }: { draft: ServiceSettings; change: Change }) {
  const { t } = useI18n();
  return (
    <Section title={t("settings.processes")}>
      <Field label={t("settings.host_mode")} hint={t(`settings.host_mode_${draft.host_mode}`)}>
        <Segmented value={draft.host_mode} onChange={(mode) => change((d) => ({ ...d, host_mode: mode }))}
          options={(["auto", "isolated", "pooled"] as const).map((mode) => ({ value: mode, label: t(`settings.host_label_${mode}`) }))} />
      </Field>
      {draft.host_mode === "pooled" && (
        <NumberField label={t("settings.pool_size")} value={draft.pool_size} min={2} max={32}
          onChange={(pool_size) => change((d) => ({ ...d, pool_size }))} />
      )}
      <NumberField label={t("settings.idle_exit")} hint={t("settings.idle_exit_hint")} value={draft.idle_exit_minutes} min={0} max={1440}
        onChange={(idle_exit_minutes) => change((d) => ({ ...d, idle_exit_minutes }))} />
    </Section>
  );
}
