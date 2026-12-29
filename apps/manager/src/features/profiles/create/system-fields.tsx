import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { editorApi } from "@/shared/api/editor";
import type { DeviceClass, OsName } from "@/shared/api/types";
import { flag } from "@/shared/lib/format";
import { Field, Line } from "@/shared/ui/input";
import { Segmented } from "@/shared/ui/segmented";
import { Select } from "@/shared/ui/select";
import { SwitchRow } from "@/shared/ui/switch-row";
import { ForeignOsNotice } from "../foreign-os";
import { countryOptions } from "./describe";
import { kindChoices, type Form, type KindChoice, type OsChoice } from "./form";

const KIND_NAMES = { auto: "create.kind_auto", desktop: "create.kind_desktop", laptop: "create.kind_laptop" } as const satisfies Record<KindChoice, string>;

/** The kinds of computers this one can be as `os`; empty until the service said it. */
function useKinds(os: OsName | undefined): DeviceClass[] {
  const [known, setKnown] = React.useState<{ os?: OsName; kinds: DeviceClass[] } | null>(null);
  React.useEffect(() => {
    let live = true;
    editorApi.catalog(os).then(
      ({ classes }) => {
        if (live) setKnown({ os, kinds: classes });
      },
      () => undefined,
    );
    return () => {
      live = false;
    };
  }, [os]);
  return known && known.os === os ? known.kinds : [];
}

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
  const kinds = kindChoices(useKinds(form.os === "host" ? undefined : form.os));
  // Another system may not offer the kind chosen before.
  const lost = !kinds.includes(form.kind);
  React.useEffect(() => {
    if (lost) onChange({ kind: "auto" });
  }, [lost, onChange]);
  const countries = React.useMemo(
    () => [{ value: "", label: t("create.country_auto") }, ...countryOptions(language).map(({ code, name }) => ({ value: code, label: name, note: code, icon: flag(code) }))],
    [language, t],
  );
  return (
    <div className="flex flex-col gap-4">
      <Line label={t("create.os")}>
        <Segmented value={form.os} options={systems} onChange={(os) => onChange({ os })} />
        <ForeignOsNotice os={form.os === "host" ? null : form.os} />
      </Line>
      <div className="grid grid-cols-2 gap-3">
        <Field label={t("create.kind")} hint={kinds.includes("laptop") ? undefined : t("create.no_laptop")}>
          <Select value={form.kind} choices={kinds.map((value) => ({ value, label: t(KIND_NAMES[value]) }))} onChange={(kind) => onChange({ kind })} />
        </Field>
        <Field label={t("create.country")}>
          <Select testId="create-country" value={form.country} choices={countries} onChange={(country) => onChange({ country })} />
        </Field>
      </div>
      <p className="-mt-2 text-[12px] text-text-3">{t("create.country_hint")}</p>
      <SwitchRow className="lx-group px-4 py-3" label={t("create.like_host")} hint={t("create.like_host_hint")} checked={form.likeHost} onChange={(likeHost) => onChange({ likeHost })} />
    </div>
  );
}
