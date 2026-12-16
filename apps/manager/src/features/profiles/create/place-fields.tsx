import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { Select } from "@/shared/ui/select";
import { Field, Input } from "@/shared/ui/input";
import type { Form } from "./form";
import { PROTOCOLS, type ProxyProtocol } from "./proxy-lines";

interface Props {
  form: Form;
  onChange: (patch: Partial<Form>) => void;
  folders: string[];
}

/** Folder and tags, the same in both modes. */
export function PlaceFields({ form, onChange, folders }: Props) {
  const { t } = useI18n();
  return (
    <div className="grid grid-cols-2 gap-3">
      <Field label={t("create.folder")}>
        <Input list="profile-folders" value={form.folder} maxLength={120} placeholder={t("create.folder_none")} onChange={(event) => onChange({ folder: event.target.value })} />
      </Field>
      <Field label={t("create.tags")} hint={t("create.tags_hint")}>
        <Input value={form.tags} placeholder="eu, shop" onChange={(event) => onChange({ tags: event.target.value })} />
      </Field>
      <datalist id="profile-folders">
        {folders.map((name) => (
          <option key={name} value={name} />
        ))}
      </datalist>
    </div>
  );
}

/** The type of proxy lines written without a scheme (`host:port:user:pass`). */
export function ProtocolSelect({ value, onChange, className }: { value: ProxyProtocol; onChange: (protocol: ProxyProtocol) => void; className?: string }) {
  const { t } = useI18n();
  return (
    <Select aria-label={t("create.protocol")} value={value} onChange={(event) => onChange(event.target.value as ProxyProtocol)} className={cn("w-[112px]", className)}>
      {PROTOCOLS.map((protocol) => (
        <option key={protocol} value={protocol}>
          {protocol.toUpperCase()}
        </option>
      ))}
    </Select>
  );
}
