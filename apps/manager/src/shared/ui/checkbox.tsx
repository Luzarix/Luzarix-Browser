import { Check, Minus } from "lucide-react";
import { cn } from "@/shared/lib/cn";

/**
 * A light checkbox for table rows (thousands of them): a plain button, no portal or state of its own.
 * `mixed` shows a dash (some rows of the table are selected).
 */
export function Checkbox({
  checked,
  mixed,
  label,
  onToggle,
  className,
}: {
  checked: boolean;
  mixed?: boolean;
  label: string;
  onToggle: (event: React.MouseEvent) => void;
  className?: string;
}) {
  return (
    <button
      type="button"
      role="checkbox"
      aria-checked={mixed ? "mixed" : checked}
      aria-label={label}
      onClick={(event) => {
        event.stopPropagation();
        onToggle(event);
      }}
      className={cn(
        "grid size-[18px] shrink-0 cursor-pointer place-items-center rounded-[6px] border outline-none focus-visible:shadow-glow",
        checked || mixed
          ? "border-brand-400 bg-brand-500 text-white shadow-[inset_0_1px_0_rgba(255,255,255,.25)]"
          : "border-brand-200/35 bg-ink/45 group-hover:border-brand-300 hover:bg-brand-400/25",
        className,
      )}
    >
      {mixed ? <Minus className="size-3" strokeWidth={3} /> : checked && <Check className="size-3" strokeWidth={3.5} />}
    </button>
  );
}
