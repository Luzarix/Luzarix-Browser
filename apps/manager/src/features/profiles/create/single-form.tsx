import { useI18n } from "@/i18n/i18n";
import { proxyUrl } from "@/shared/lib/proxy-lines";
import { Field, Input } from "@/shared/ui/input";
import { FingerprintPreview } from "./fingerprint-preview";
import type { Form } from "./form";
import { PlaceFields, ProtocolSelect } from "./place-fields";
import { SystemFields } from "./system-fields";
import type { Preview } from "./use-preview";

interface Props {
  form: Form;
  onChange: (patch: Partial<Form>) => void;
  folders: string[];
  preview: Preview;
}

function ProxyField({ form, onChange }: Pick<Props, "form" | "onChange">) {
  const { t } = useI18n();
  const invalid = form.proxy.trim() !== "" && !proxyUrl(form.proxy, form.protocol);
  return (
    <Field label={t("create.proxy")} hint={t("create.proxy_hint")} error={invalid ? t("create.proxy_invalid") : undefined}>
      <div className="flex gap-2">
        <Input value={form.proxy} placeholder={t("proxy.none")} onChange={(event) => onChange({ proxy: event.target.value })} className="font-mono text-[13px]" />
        <ProtocolSelect value={form.protocol} onChange={(protocol) => onChange({ protocol })} />
      </div>
    </Field>
  );
}

/** One profile with every choice, and the fingerprint it will get, before it is created. */
export function SingleForm({ form, onChange, folders, preview }: Props) {
  const { t } = useI18n();
  return (
    <div className="grid grid-cols-[minmax(0,1fr)_340px] gap-5">
      <div className="flex flex-col gap-4">
        <Field label={t("create.name")}>
          <Input autoFocus value={form.name} maxLength={120} onChange={(event) => onChange({ name: event.target.value })} />
        </Field>
        <PlaceFields form={form} onChange={onChange} folders={folders} />
        <SystemFields form={form} onChange={onChange} />
        <ProxyField form={form} onChange={onChange} />
      </div>
      <FingerprintPreview preview={preview} />
    </div>
  );
}
