import * as React from "react";
import { cn } from "@/shared/lib/cn";
import { useGlide } from "./glide";

export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
  icon?: React.ReactNode;
  /** What the choice means, shown on hover. */
  hint?: string;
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

/** The blue pill behind the chosen item. */
export const PILL = "absolute inset-0 rounded-full bg-brand-500 shadow-[inset_0_1px_0_rgba(255,255,255,.25),0_4px_14px_-6px_rgba(46,91,240,.95)]";

/** A row of mutually exclusive choices on a sunken track, the chosen one on a blue pill; never narrower than its labels. */
export function Segmented<T extends string>({ value, options, onChange, compact, iconsOnly, className, testId }: SegmentedProps<T>) {
  const { group, mark } = useGlide<HTMLDivElement>(value);
  return (
    <div ref={group} role="radiogroup" data-testid={testId} className={cn("lx-well grid shrink-0 grid-flow-col gap-0.5 rounded-full p-[3px]", compact ? "auto-cols-max" : "auto-cols-fr", className)}>
      {options.map((option) => {
        const chosen = option.value === value;
        return (
          <button
            key={option.value}
            type="button"
            role="radio"
            aria-checked={chosen}
            title={option.hint ?? (iconsOnly ? option.label : undefined)}
            onClick={() => onChange(option.value)}
            className={cn(
              "relative flex cursor-pointer items-center justify-center rounded-full text-[13px] font-medium whitespace-nowrap outline-none transition-colors duration-100 focus-visible:shadow-glow [&_svg]:size-4 [&_svg]:shrink-0",
              compact ? "h-7" : "h-8",
              iconsOnly ? "w-9" : "px-3.5",
              chosen ? "text-white" : "text-text-2 hover:bg-white/[0.07] hover:text-foreground",
            )}
          >
            {chosen && <span ref={mark} aria-hidden className={PILL} />}
            <span className="relative flex min-w-0 items-center gap-2">
              {option.icon}
              <span className={cn(iconsOnly && "sr-only")}>{option.label}</span>
            </span>
          </button>
        );
      })}
    </div>
  );
}
