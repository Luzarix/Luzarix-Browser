import * as React from "react";
import { cn } from "@/shared/lib/cn";
import { IconPlate, type Hue } from "./icon-plate";

/** Nothing to show: an icon on the dots of the Luzarix canvas, one line of what is missing, one of why, and what can be
 * done about it. */
export function EmptyState({ icon: Icon, title, text, action, hue, className }: {
  icon: React.ComponentType;
  title: string;
  text?: string;
  action?: React.ReactNode;
  hue?: Hue;
  className?: string;
}) {
  return (
    <div data-hue={hue} className={cn("relative flex h-full flex-col items-center justify-center gap-4 overflow-hidden px-6 text-center", className)}>
      <span aria-hidden className="lx-dots absolute top-1/2 left-1/2 h-[380px] w-[620px] -translate-x-1/2 -translate-y-[62%]" />
      <span aria-hidden className="absolute top-1/2 left-1/2 h-[260px] w-[460px] -translate-x-1/2 -translate-y-[70%] bg-[radial-gradient(closest-side,var(--hue-bloom),transparent)]" />
      <span className="relative grid size-20 place-items-center rounded-[24px] border border-white/10 bg-surface-1 shadow-e3">
        <IconPlate size="lg"><Icon /></IconPlate>
      </span>
      <div className="relative flex cursor-text flex-col gap-1.5 select-text">
        <p className="text-[17px] font-semibold tracking-[-0.015em]">{title}</p>
        {text && <p className="max-w-[400px] text-[13px] leading-relaxed break-words text-text-2">{text}</p>}
      </div>
      {action && <div className="relative mt-1 flex flex-wrap items-center justify-center gap-2">{action}</div>}
    </div>
  );
}

/** A screen whose contents are on their way. */
export function LoadingState({ text }: { text: string }) {
  return (
    <div role="status" className="flex h-full animate-pulse-soft flex-col gap-3 p-5">
      <span className="sr-only">{text}</span>
      {Array.from({ length: 7 }, (_, index) => <span key={index} aria-hidden style={{ opacity: 1 - index * 0.13 }} className="h-11 rounded-[12px] bg-white/[0.055]" />)}
    </div>
  );
}
