import { useI18n } from "@/i18n/i18n";
import type { ProfileColor } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { COLOR_MARKS } from "./marks";

const COLORS = Object.keys(COLOR_MARKS) as ProfileColor[];

/** The colour mark of a profile: one of the colours, or none. */
export function ColorRow({ value, onChange }: { value?: ProfileColor; onChange: (color?: ProfileColor) => void }) {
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
