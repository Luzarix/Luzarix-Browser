import * as React from "react";

interface PageHeaderProps {
  icon: React.ComponentType<{ className?: string }>;
  title: string;
  /** How many things the page shows, small beside the title. */
  count?: string;
  /** The page's actions at the right of the title, the main one last. */
  actions?: React.ReactNode;
  /** What narrows the list: search, filters, the view. */
  children?: React.ReactNode;
}

/** The top of a list page: what it is and what can be done on the first row, what is shown on the second. */
export function PageHeader({ icon: Icon, title, count, actions, children }: PageHeaderProps) {
  return (
    <header className="flex shrink-0 flex-col gap-3 px-5 pt-4 pb-3">
      <div className="flex h-9 items-center gap-3">
        <span className="lx-aurora-fill grid size-9 shrink-0 place-items-center rounded-[11px] text-white shadow-[inset_0_1px_0_rgba(255,255,255,.35),0_8px_22px_-8px_rgba(91,140,255,.95)]">
          <Icon className="size-[18px]" />
        </span>
        <h1 className="truncate text-[20px] font-semibold tracking-tight">{title}</h1>
        {count && <span className="shrink-0 pt-0.5 text-[13px] text-text-2 tabular-nums">{count}</span>}
        <div className="ml-auto flex shrink-0 items-center gap-2">{actions}</div>
      </div>
      {children && <div className="flex items-center gap-2">{children}</div>}
    </header>
  );
}
