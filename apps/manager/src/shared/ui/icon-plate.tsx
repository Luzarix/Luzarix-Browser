import * as React from "react";
import { cn } from "@/shared/lib/cn";

/** What a surface is lit in: the brand, a neighbour on the aurora, or a state (`shared/styles/tokens.css`). */
export type Hue = "brand" | "cyan" | "violet" | "success" | "warning" | "danger";

const SIZES = {
  sm: "size-7 rounded-[9px] [&_svg]:size-4",
  md: "size-9 rounded-[11px] [&_svg]:size-[18px]",
  lg: "size-14 rounded-[18px] [&_svg]:size-6",
} as const;

/** An icon on a plate lit in its hue: its own, or the one of the surface around it. */
export function IconPlate({ hue, size = "sm", className, children }: { hue?: Hue; size?: keyof typeof SIZES; className?: string; children: React.ReactNode }) {
  return (
    <span data-hue={hue} className={cn("grid shrink-0 place-items-center bg-(--hue-plate) text-(--hue-ink) shadow-[inset_0_1px_0_rgba(255,255,255,.08)]", SIZES[size], className)}>
      {children}
    </span>
  );
}
