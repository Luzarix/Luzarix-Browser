import * as React from "react";
import { cn } from "@/shared/lib/cn";

/** An empty screen: an icon, one line of title, one of text, and at most one action. */
export function EmptyState({
  icon: Icon,
  title,
  text,
  action,
  className,
}: {
  icon: React.ComponentType<{ className?: string }>;
  title: string;
  text?: string;
  action?: React.ReactNode;
  className?: string;
}) {
  return (
    <div className={cn("flex h-full flex-col items-center justify-center gap-3 px-6 text-center", className)}>
      <span className="grid size-14 place-items-center rounded-[18px] border border-white/[0.08] bg-white/[0.03] text-brand-300 shadow-e2">
        <Icon className="size-6" />
      </span>
      <div className="flex flex-col gap-1">
        <p className="text-[15px] font-semibold tracking-tight">{title}</p>
        {text && <p className="max-w-[380px] text-[13px] text-text-2">{text}</p>}
      </div>
      {action && <div className="mt-1">{action}</div>}
    </div>
  );
}
