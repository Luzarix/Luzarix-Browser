import * as React from "react";
import { cn } from "@/shared/lib/cn";

export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
  icon?: React.ReactNode;
}

interface SegmentedProps<T extends string> {
  value: T;
  options: SegmentedOption<T>[];
  onChange: (value: T) => void;
  /** For toolbars: lower, and every choice as wide as its label. */
  compact?: boolean;
  /** Only the icons are drawn; the labels are read out and shown on hover. */
  iconsOnly?: boolean;
  className?: string;
  /** The name checks of the interface find this row by. */
  testId?: string;
}

/** A row of mutually exclusive choices; never narrower than its labels. */
export function Segmented<T extends string>({ value, options, onChange, compact, iconsOnly, className, testId }: SegmentedProps<T>) {
  return (
    <div role="radiogroup" data-testid={testId}
      className={cn("grid shrink-0 grid-flow-col gap-1 rounded-[12px] border border-line bg-surface-2/60 p-1", compact ? "auto-cols-max" : "auto-cols-fr", className)}>
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          role="radio"
          aria-checked={option.value === value}
          title={iconsOnly ? option.label : undefined}
          onClick={() => onChange(option.value)}
          className={cn(
            "flex cursor-pointer items-center justify-center gap-2 rounded-[9px] text-[13px] font-medium whitespace-nowrap transition-[background,color,box-shadow] duration-200 ease-lx [&_svg]:size-4 [&_svg]:shrink-0",
            compact ? "h-7" : "h-8",
            iconsOnly ? "w-8" : "px-3",
            option.value === value
              ? "bg-[linear-gradient(180deg,rgba(91,140,255,.55),rgba(46,91,240,.5))] text-white shadow-[inset_0_0_0_1px_rgba(143,176,255,.55),inset_0_1px_0_rgba(255,255,255,.22),0_6px_16px_-8px_rgba(46,91,240,1)]"
              : "text-text-2 hover:bg-white/[0.09] hover:text-foreground",
          )}
        >
          {option.icon}
          <span className={cn(iconsOnly && "sr-only")}>{option.label}</span>
        </button>
      ))}
    </div>
  );
}
