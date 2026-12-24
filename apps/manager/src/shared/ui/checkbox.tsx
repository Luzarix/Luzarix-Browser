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
        "grid size-[18px] shrink-0 place-items-center rounded-[6px] border transition-[background,border-color,box-shadow] duration-150",
        checked || mixed
          ? "border-brand-400 bg-brand-500 text-white shadow-[0_0_10px_-2px_rgba(46,91,240,.9)]"
          : "border-brand-200/40 bg-white/[0.05] group-hover:border-brand-300 hover:border-brand-300 hover:bg-brand-400/20",
        className,
      )}
    >
      {mixed ? <Minus className="size-3" strokeWidth={3} /> : checked && <Check className="size-3 animate-pop" strokeWidth={3.5} />}
    </button>
  );
}
