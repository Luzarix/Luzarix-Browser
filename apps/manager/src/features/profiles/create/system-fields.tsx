import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { Field } from "@/shared/ui/input";
import { Segmented } from "@/shared/ui/segmented";
import { Select } from "@/shared/ui/select";
import { Switch } from "@/shared/ui/switch";
import { ForeignOsNotice } from "../foreign-os";
import { countryOptions } from "./describe";
import type { Form, KindChoice, OsChoice } from "./form";

interface Props {
  form: Form;
  onChange: (patch: Partial<Form>) => void;
}

/** What the fingerprint must fit: system, kind of computer, country, and whether to take this computer's values. */
export function SystemFields({ form, onChange }: Props) {
  const { t, language } = useI18n();
  const systems: { value: OsChoice; label: string }[] = [
    { value: "host", label: t("os.host") },
    { value: "windows", label: t("os.windows") },
    { value: "macos", label: t("os.macos") },
  ];
  const countries = React.useMemo(() => countryOptions(language), [language]);
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-col gap-1.5">
        <span className="text-[12px] font-medium tracking-wide text-text-2">{t("create.os")}</span>
        <Segmented value={form.os} options={systems} onChange={(os) => onChange({ os })} />
        <ForeignOsNotice os={form.os === "host" ? null : form.os} />
      </div>
      <div className="grid grid-cols-2 gap-3">
        <Field label={t("create.kind")}>
          <Select value={form.kind} onChange={(event) => onChange({ kind: event.target.value as KindChoice })}>
            <option value="auto">{t("create.kind_auto")}</option>
            <option value="desktop">{t("create.kind_desktop")}</option>
            <option value="laptop">{t("create.kind_laptop")}</option>
          </Select>
        </Field>
        <Field label={t("create.country")}>
          <Select value={form.country} onChange={(event) => onChange({ country: event.target.value })}>
            <option value="">{t("create.country_auto")}</option>
            {countries.map((country) => (
              <option key={country.code} value={country.code}>
                {country.name}
              </option>
            ))}
          </Select>
        </Field>
      </div>
      <p className="-mt-2 text-[12px] text-text-3">{t("create.country_hint")}</p>
      <label className="flex cursor-pointer items-start gap-3 rounded-[12px] border border-white/[0.06] bg-white/[0.02] px-3 py-2.5">
        <Switch checked={form.likeHost} onCheckedChange={(likeHost) => onChange({ likeHost })} className="mt-0.5" />
        <span className="flex flex-col gap-0.5">
          <span className="text-[13px] font-medium">{t("create.like_host")}</span>
          <span className="text-[12px] text-text-3">{t("create.like_host_hint")}</span>
        </span>
      </label>
    </div>
  );
}
