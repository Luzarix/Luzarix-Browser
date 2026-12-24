import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { tagsFrom } from "@/shared/lib/tags";
import { Field, Input, controlClass } from "@/shared/ui/input";
import { ColorRow } from "../color-row";
import type { Editor } from "./use-editor";

/** The profile's own details: name, folder, tags, colour mark, notes (`profiles.update` `meta`). */
export function MetaCard({ editor }: { editor: Editor }) {
  const { t } = useI18n();
  const draft = editor.draft;
  if (!draft) return null;
  const blank = draft.name.trim() === "";
  return (
    <section className="flex flex-col gap-3 rounded-[14px] border border-white/[0.07] bg-surface-2/50 p-4">
      <div className="grid grid-cols-2 gap-3">
        <Field label={t("create.name")} error={blank ? t("editor.name_required") : undefined}>
          <Input data-testid="editor-name" value={draft.name} maxLength={128} onChange={(event) => editor.edit("name", event.target.value)} />
        </Field>
        <Field label={t("create.folder")}>
          <Input value={draft.folder ?? ""} maxLength={64} placeholder={t("create.folder_none")} onChange={(event) => editor.edit("folder", event.target.value || undefined)} />
        </Field>
        <Field label={t("create.tags")} hint={t("create.tags_hint")}>
          <Input data-testid="editor-tags" key={(draft.tags ?? []).join(",")} defaultValue={(draft.tags ?? []).join(", ")} placeholder="eu, shop"
            onBlur={(event) => editor.edit("tags", tagsFrom(event.target.value))} />
        </Field>
        <ColorRow value={draft.color} onChange={(color) => editor.edit("color", color)} />
      </div>
      <Field label={t("editor.notes")}>
        <textarea data-testid="editor-notes" value={draft.notes ?? ""} rows={2} onChange={(event) => editor.edit("notes", event.target.value)}
          className={cn(controlClass, "h-auto min-h-16 py-2")} />
      </Field>
    </section>
  );
}
