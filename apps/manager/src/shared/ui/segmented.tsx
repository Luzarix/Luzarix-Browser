import { cn } from "@/shared/lib/cn";

export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
}

/** A row of mutually exclusive choices; `compact` for toolbars. */
export function Segmented<T extends string>({
  value,
  options,
  onChange,
  compact,
  className,
  testId,
}: {
  value: T;
  options: SegmentedOption<T>[];
  onChange: (value: T) => void;
  compact?: boolean;
  className?: string;
  /** The name checks of the interface find this row by. */
  testId?: string;
}) {
  return (
    <div role="radiogroup" data-testid={testId} className={cn("grid auto-cols-fr grid-flow-col gap-1 rounded-[12px] border border-line bg-surface-2/60 p-1", className)}>
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          role="radio"
          aria-checked={option.value === value}
          onClick={() => onChange(option.value)}
          className={cn(
            "rounded-[9px] px-3 text-[13px] font-medium whitespace-nowrap transition-[background,color,box-shadow] duration-200 ease-lx",
            compact ? "h-7" : "h-8",
            option.value === value
              ? "bg-brand-500/20 text-foreground shadow-[inset_0_0_0_1px_rgba(91,140,255,.45)]"
              : "text-text-2 hover:bg-white/[0.05] hover:text-foreground",
          )}
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}
