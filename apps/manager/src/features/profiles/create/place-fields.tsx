import { useI18n } from "@/i18n/i18n";
import { Disclosure } from "@/shared/ui/disclosure";
import { Field, Input, TextArea } from "@/shared/ui/input";
import { ColorRow } from "../color-row";
import { FolderField } from "../folders/folder-field";
import type { Folder } from "../folders/list";
import type { Form } from "./form";

interface Props {
  form: Form;
  onChange: (patch: Partial<Form>) => void;
}

/** Folder and tags, the same in both modes. */
export function PlaceFields({ form, onChange, folders }: Props & { folders: Folder[] }) {
  const { t } = useI18n();
  return (
    <div className="grid grid-cols-2 gap-3">
      <FolderField value={form.folder} folders={folders} onValue={(folder) => onChange({ folder })} />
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
