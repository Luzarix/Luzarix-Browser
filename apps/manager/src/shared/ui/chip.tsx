import * as React from "react";
import { cn } from "@/shared/lib/cn";

const TONES = {
  neutral: "border-brand-200/18 bg-white/[0.08] text-text-2",
  brand: "border-brand-400/45 bg-brand-500/25 text-brand-200",
  success: "border-success/35 bg-success/14 text-success",
  warning: "border-warning/35 bg-warning/14 text-warning",
  danger: "border-danger/35 bg-danger/14 text-danger",
} as const;

export type ChipTone = keyof typeof TONES;

/** A small rounded label: a tag, a proxy, a count. */
export function Chip({ tone = "neutral", className, ...props }: React.ComponentProps<"span"> & { tone?: ChipTone }) {
  return (
    <span
      className={cn(
        "inline-flex h-6 max-w-full min-w-0 items-center gap-1.5 truncate rounded-full border px-2 text-[12px] leading-none font-medium",
        TONES[tone],
        className,
      )}
      {...props}
    />
  );
}
