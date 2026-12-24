import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { flag } from "@/shared/lib/format";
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
  const kinds: { value: KindChoice; label: string }[] = [
    { value: "auto", label: t("create.kind_auto") },
    { value: "desktop", label: t("create.kind_desktop") },
    { value: "laptop", label: t("create.kind_laptop") },
  ];
  const countries = React.useMemo(
    () => [{ value: "", label: t("create.country_auto") }, ...countryOptions(language).map(({ code, name }) => ({ value: code, label: name, note: code, icon: flag(code) }))],
    [language, t],
  );
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-col gap-1.5">
        <span className="text-[12px] font-medium tracking-wide text-text-2">{t("create.os")}</span>
        <Segmented value={form.os} options={systems} onChange={(os) => onChange({ os })} />
        <ForeignOsNotice os={form.os === "host" ? null : form.os} />
      </div>
      <div className="grid grid-cols-2 gap-3">
        <Field label={t("create.kind")}>
          <Select value={form.kind} choices={kinds} onChange={(kind) => onChange({ kind })} />
        </Field>
        <Field label={t("create.country")}>
          <Select value={form.country} choices={countries} onChange={(country) => onChange({ country })} />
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
