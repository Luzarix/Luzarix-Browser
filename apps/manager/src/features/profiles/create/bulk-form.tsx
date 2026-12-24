import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { controlClass, Field, Input } from "@/shared/ui/input";
import { NumberInput } from "@/shared/ui/number-input";
import { cn } from "@/shared/lib/cn";
import { readProxyLines } from "@/shared/lib/proxy-lines";
import { MAX_COUNT, type Form } from "./form";
import { PlaceFields, ProtocolSelect } from "./place-fields";
import { SystemFields } from "./system-fields";

interface Props {
  form: Form;
  onChange: (patch: Partial<Form>) => void;
  folders: string[];
}

function ProxiesField({ form, onChange }: Pick<Props, "form" | "onChange">) {
  const { t, tp } = useI18n();
  const lines = React.useMemo(() => readProxyLines(form.proxies, form.protocol), [form.proxies, form.protocol]);
  const summary = lines.urls.length > 0 ? tp("create.proxies_count", lines.urls.length) : t("create.proxies_none");
  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex items-center justify-between gap-3">
        <span className="text-[12px] font-medium tracking-wide text-text-2">{t("create.proxies")}</span>
        <ProtocolSelect value={form.protocol} onChange={(protocol) => onChange({ protocol })} className="h-8 text-[13px]" />
      </div>
      <textarea
        value={form.proxies}
        rows={4}
        spellCheck={false}
        placeholder={"socks5://user:pass@host:port\nhost:port:user:pass"}
        onChange={(event) => onChange({ proxies: event.target.value })}
        className={cn(controlClass, "h-auto resize-none py-2 font-mono text-[12px] leading-5")}
      />
      <span className="text-[12px] text-text-3">{summary}</span>
      {lines.rejected.length > 0 && (
        <span className="text-[12px] text-warning">{t("create.proxies_rejected", { lines: lines.rejected.slice(0, 12).join(", ") })}</span>
      )}
    </div>
  );
}

/** Many profiles at once: a name with numbers, how many, the same choices, and proxies given in turn. */
export function BulkForm({ form, onChange, folders }: Props) {
  const { t } = useI18n();
  return (
    <div className="flex flex-col gap-4">
      <div className="grid grid-cols-[1fr_140px] gap-3">
        <Field label={t("create.name")} hint={t("create.count_hint")}>
          <Input autoFocus value={form.name} maxLength={110} onChange={(event) => onChange({ name: event.target.value })} />
        </Field>
        <Field label={t("create.count")}>
          <NumberInput min={1} max={MAX_COUNT} value={form.count} onChange={(count) => onChange({ count })} />
        </Field>
      </div>
      <PlaceFields form={form} onChange={onChange} folders={folders} />
      <SystemFields form={form} onChange={onChange} />
      <ProxiesField form={form} onChange={onChange} />
    </div>
  );
}
