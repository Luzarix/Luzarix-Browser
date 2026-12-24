import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { PROTOCOLS, type ProxyProtocol } from "@/shared/lib/proxy-lines";
import { Field, Input } from "@/shared/ui/input";
import { Select } from "@/shared/ui/select";
import { SuggestInput } from "@/shared/ui/suggest-input";
import type { Form } from "./form";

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
        <SuggestInput value={form.folder} suggestions={folders} maxLength={120} placeholder={t("create.folder_none")} onValue={(folder) => onChange({ folder })} />
      </Field>
      <Field label={t("create.tags")} hint={t("create.tags_hint")}>
        <Input value={form.tags} placeholder="eu, shop" onChange={(event) => onChange({ tags: event.target.value })} />
      </Field>
    </div>
  );
}

const TYPES = PROTOCOLS.map((protocol) => ({ value: protocol, label: protocol.toUpperCase() }));

/** The type of proxy lines written without a scheme (`host:port:user:pass`). */
export function ProtocolSelect({ value, onChange, className }: { value: ProxyProtocol; onChange: (protocol: ProxyProtocol) => void; className?: string }) {
  const { t } = useI18n();
  return <Select aria-label={t("create.protocol")} value={value} choices={TYPES} onChange={onChange} className={cn("w-[118px] shrink-0", className)} />;
}
