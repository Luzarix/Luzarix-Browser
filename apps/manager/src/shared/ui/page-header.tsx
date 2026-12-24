import * as React from "react";
import { IconPlate } from "./icon-plate";

interface PageHeaderProps {
  icon: React.ComponentType;
  title: string;
  /** How many things the page shows, small beside the title. */
  count?: string;
  /** The page's actions at the right of the title, the main one last. */
  actions?: React.ReactNode;
  /** What narrows the list: search, filters, the view. */
  children?: React.ReactNode;
}

/** The top of a page: what it is and what can be done on the first row, what is shown on the second. */
export function PageHeader({ icon: Icon, title, count, actions, children }: PageHeaderProps) {
  return (
    <header className="flex shrink-0 flex-col gap-3.5 px-5 pt-4 pb-3.5">
      <div className="flex h-10 items-center gap-3">
        <IconPlate size="md" className="size-10 rounded-[12px]"><Icon /></IconPlate>
        <h1 className="truncate text-[21px] font-semibold tracking-[-0.025em]">{title}</h1>
        {count && <span className="shrink-0 rounded-full border border-white/10 bg-white/[0.055] px-2.5 py-0.5 text-[12px] font-medium text-text-2 tabular-nums">{count}</span>}
        <div className="ml-auto flex shrink-0 items-center gap-2">{actions}</div>
      </div>
      {children && <div className="flex items-center gap-2">{children}</div>}
    </header>
  );
}
