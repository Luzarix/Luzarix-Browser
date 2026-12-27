import { Activity } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ServiceSettings } from "@/shared/api/types";
import { Card } from "@/shared/ui/card";
import { Field } from "@/shared/ui/input";
import { NumberInput } from "@/shared/ui/number-input";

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

export function ProcessSection({ draft, change }: { draft: ServiceSettings; change: Change }) {
  const { t } = useI18n();
  return (
    <Card lit icon={Activity} title={t("settings.processes")}>
      <NumberField label={t("settings.idle_exit")} hint={t("settings.idle_exit_hint")} value={draft.idle_exit_minutes} min={0} max={1440}
        onChange={(idle_exit_minutes) => change((d) => ({ ...d, idle_exit_minutes }))} />
    </Card>
  );
}
