import { useI18n } from "@/i18n/i18n";
import type { ProfileColor } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { Line } from "@/shared/ui/input";
import { COLOR_MARKS } from "./marks";

const COLORS = Object.keys(COLOR_MARKS) as ProfileColor[];

/** The colour mark of a profile: one of the colours, or none. */
export function ColorRow({ value, onChange }: { value?: ProfileColor; onChange: (color?: ProfileColor) => void }) {
  const { t } = useI18n();
  const dot = "flex size-7 items-center cursor-pointer justify-center rounded-full border outline-none transition-[border-color,box-shadow] duration-100 focus-visible:shadow-glow";
  return (
    <Line label={t("editor.color")}>
      <div className="flex h-10 flex-wrap items-center gap-1.5" role="radiogroup" aria-label={t("editor.color")}>
        <button type="button" role="radio" aria-checked={!value} aria-label={t("editor.color_none")} onClick={() => onChange(undefined)}
          className={cn(dot, !value ? "border-brand-300 bg-brand-500/20" : "border-line hover:border-brand-300/45")}>
          <span className="h-px w-3.5 rotate-45 bg-text-3" />
        </button>
        {COLORS.map((color) => (
          <button key={color} type="button" role="radio" aria-checked={value === color} aria-label={t(`color.${color}`)}
            data-testid={`editor-color-${color}`} onClick={() => onChange(color)}
            className={cn(dot, value === color ? "border-brand-300 bg-brand-500/20" : "border-transparent hover:border-brand-300/45")}>
            <span style={{ background: COLOR_MARKS[color] }} className="size-4 rounded-full shadow-[inset_0_1px_0_rgba(255,255,255,.35)]" />
          </button>
        ))}
      </div>
    </Line>
  );
}
