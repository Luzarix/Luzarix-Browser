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
        "grid size-4 shrink-0 place-items-center rounded-[5px] border transition-[background,border-color,box-shadow] duration-150",
        checked || mixed
          ? "border-brand-400 bg-brand-500 text-white shadow-[0_0_10px_-2px_rgba(46,91,240,.9)]"
          : "border-white/20 bg-white/[0.03] hover:border-white/35",
        className,
      )}
    >
      {mixed ? <Minus className="size-3" strokeWidth={3} /> : checked && <Check className="size-3" strokeWidth={3} />}
    </button>
  );
}
