import type * as React from "react";

/** One fact of a device: its icon and name, the value under them, and at the right what can be done with it. */
export function Fact({ icon: Icon, label, value, aside }: { icon: React.ComponentType<{ className?: string }>; label: string; value: string; aside?: React.ReactNode }) {
  return (
    <div className="flex min-h-11 items-center gap-3">
      <Icon className="size-4 shrink-0 text-brand-300" />
      <span className="flex min-w-0 flex-1 flex-col gap-px">
        <span className="text-[11.5px] leading-4 text-text-3">{label}</span>
        <span className="text-[13px] leading-[18px] break-words">{value}</span>
      </span>
      {aside}
    </div>
  );
}
