import { Lock, LockOpen } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { Tooltip } from "@/shared/ui/tooltip";

/** Fixes a value for "Regenerate", or lets it be picked anew (ADR 0009). */
export function LockButton({ locked, disabled, onToggle }: { locked: boolean; disabled: boolean; onToggle: () => void }) {
  const { t } = useI18n();
  const Icon = locked ? Lock : LockOpen;
  return (
    <Tooltip label={locked ? t("editor.locked") : t("editor.auto")}>
      <button
        type="button"
        aria-pressed={locked}
        aria-label={locked ? t("editor.unlock") : t("editor.lock")}
        disabled={disabled}
        onClick={onToggle}
        className={cn("grid size-7 shrink-0 cursor-pointer place-items-center rounded-full outline-none transition-colors duration-100 focus-visible:shadow-glow disabled:cursor-default disabled:opacity-40",
          locked ? "bg-brand-500/25 text-brand-200 hover:bg-brand-500/40" : "text-text-3 hover:bg-white/[0.08] hover:text-foreground")}
      >
        <Icon className="size-3.5" />
      </button>
    </Tooltip>
  );
}
