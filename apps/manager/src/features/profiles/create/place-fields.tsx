import { useI18n } from "@/i18n/i18n";
import { Disclosure } from "@/shared/ui/disclosure";
import { Field, Input, TextArea } from "@/shared/ui/input";
import { SuggestInput } from "@/shared/ui/suggest-input";
import { ColorRow } from "../color-row";
import type { Form } from "./form";

interface Props {
  form: Form;
  onChange: (patch: Partial<Form>) => void;
}

/** Folder and tags, the same in both modes. */
export function PlaceFields({ form, onChange, folders }: Props & { folders: string[] }) {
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

/** The colour mark and the notes: for the user's eyes only, folded away. */
export function NoteFields({ form, onChange }: Props) {
  const { t } = useI18n();
  return (
    <Disclosure label={t("create.marks")}>
      <ColorRow value={form.color} onChange={(color) => onChange({ color })} />
      <Field label={t("editor.notes")}>
        <TextArea value={form.notes} rows={2} onChange={(event) => onChange({ notes: event.target.value })} className="min-h-16" />
      </Field>
    </Disclosure>
  );
}
