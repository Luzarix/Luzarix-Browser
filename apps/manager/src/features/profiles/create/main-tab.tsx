import { useI18n } from "@/i18n/i18n";
import type { ProxyInfo } from "@/shared/api/types";
import { Field, Input } from "@/shared/ui/input";
import { NumberInput } from "@/shared/ui/number-input";
import type { Folder } from "../folders/list";
import { MAX_COUNT, type Form } from "./form";
import { NoteFields, PlaceFields } from "./place-fields";
import { SystemFields } from "./system-fields";
import { WayField } from "./way-field";

interface Props {
  form: Form;
  onChange: (patch: Partial<Form>) => void;
  folders: Folder[];
  proxies: ProxyInfo[];
  onSubmit: () => void;
}

function Names({ form, onChange }: Pick<Props, "form" | "onChange">) {
  const { t } = useI18n();
  const many = form.mode === "bulk";
  const name = (
    <Field label={t("create.name")} hint={many ? t("create.count_hint") : undefined}>
      <Input data-testid="create-name" autoFocus value={form.name} maxLength={many ? 110 : 120} onChange={(event) => onChange({ name: event.target.value })} />
    </Field>
  );
  if (!many) return name;
  return (
    <div className="grid grid-cols-[1fr_140px] gap-3">
      {name}
      <Field label={t("create.count")}>
        <NumberInput min={1} max={MAX_COUNT} value={form.count} onChange={(count) => onChange({ count })} />
      </Field>
    </div>
  );
}

/** Everything a profile usually needs: its name (for many: how many), way to the internet, system, folder. Enter creates. */
export function MainTab({ form, onChange, folders, proxies, onSubmit }: Props) {
  return (
    <form onSubmit={(event) => { event.preventDefault(); onSubmit(); }} className="flex flex-col gap-4">
      <Names form={form} onChange={onChange} />
      <WayField form={form} onChange={onChange} proxies={proxies} />
      <SystemFields form={form} onChange={onChange} />
      <PlaceFields form={form} onChange={onChange} folders={folders} />
      <NoteFields form={form} onChange={onChange} />
      <button type="submit" hidden />
    </form>
  );
}
