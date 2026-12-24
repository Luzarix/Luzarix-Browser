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
        className={cn("rounded-md p-1.5 transition-colors disabled:opacity-40",
          locked ? "text-brand-300 hover:bg-brand-500/15" : "text-text-3 hover:bg-white/[0.06] hover:text-text-2")}
      >
        <Icon className="size-3.5" />
      </button>
    </Tooltip>
  );
}
