import { useI18n } from "@/i18n/i18n";
import type { ProfileColor } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { tagsFrom } from "@/shared/lib/tags";
import { Field, Input, controlClass } from "@/shared/ui/input";
import { COLOR_MARKS } from "../marks";
import type { Editor } from "./use-editor";

const COLORS = Object.keys(COLOR_MARKS) as ProfileColor[];

function ColorRow({ value, onChange }: { value?: ProfileColor; onChange: (color?: ProfileColor) => void }) {
  const { t } = useI18n();
  const dot = "flex size-7 items-center justify-center rounded-full border transition-[border-color,box-shadow] duration-150";
  return (
    <div className="flex flex-col gap-1.5">
      <span className="text-[12px] font-medium tracking-wide text-text-2">{t("editor.color")}</span>
      <div className="flex flex-wrap gap-1.5" role="radiogroup" aria-label={t("editor.color")}>
        <button type="button" role="radio" aria-checked={!value} aria-label={t("editor.color_none")} onClick={() => onChange(undefined)}
          className={cn(dot, !value ? "border-brand-400/70 shadow-glow" : "border-line hover:border-white/20")}>
          <span className="h-px w-3.5 rotate-45 bg-text-3" />
        </button>
        {COLORS.map((color) => (
          <button key={color} type="button" role="radio" aria-checked={value === color} aria-label={t(`color.${color}`)}
            data-testid={`editor-color-${color}`} onClick={() => onChange(color)}
            className={cn(dot, value === color ? "border-brand-400/70 shadow-glow" : "border-transparent hover:border-white/20")}>
            <span style={{ background: COLOR_MARKS[color] }} className="size-3.5 rounded-full" />
          </button>
        ))}
      </div>
    </div>
  );
}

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
