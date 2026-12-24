import * as React from "react";

/** The name of a card with its icon on a lit tile. */
export function CardTitle({ icon: Icon, children }: { icon: React.ComponentType<{ className?: string }>; children: React.ReactNode }) {
  return (
    <h2 className="flex min-w-0 items-center gap-2.5 text-[13px] font-semibold text-text-2">
      <span className="grid size-7 shrink-0 place-items-center rounded-[9px] border border-brand-300/16 bg-brand-400/12 text-brand-300">
        <Icon className="size-4" />
      </span>
      <span className="truncate">{children}</span>
    </h2>
  );
}
