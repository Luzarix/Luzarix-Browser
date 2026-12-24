import * as React from "react";
import { cn } from "@/shared/lib/cn";
import { IconPlate, type Hue } from "./icon-plate";

interface CardProps {
  icon?: React.ComponentType;
  title: string;
  /** Beside the title: a verdict, a count. */
  note?: React.ReactNode;
  /** At the right of the title: what can be done with the card. */
  action?: React.ReactNode;
  /** Lights the card; the ones a page is about. */
  hue?: Hue;
  /** Inside a dialog, which is a lit surface itself. */
  flat?: boolean;
  className?: string;
  testId?: string;
  children: React.ReactNode;
}

/** The surface everything about one matter lies on: its icon and name, what can be done, the contents. */
export function Card({ icon: Icon, title, note, action, hue, flat, className, testId, children }: CardProps) {
  return (
    <section data-testid={testId} data-hue={hue} className={cn("flex min-w-0 flex-col gap-3.5", flat ? "lx-group p-4" : "lx-panel rounded-[18px] p-5", hue && !flat && "lx-lit", className)}>
      <header className="flex min-h-7 flex-wrap items-center gap-2.5">
        {Icon && <IconPlate hue={hue}><Icon /></IconPlate>}
        <h2 className="truncate text-[14px] font-semibold tracking-[-0.01em]">{title}</h2>
        {note}
        {action && <div className="ml-auto flex shrink-0 items-center gap-2">{action}</div>}
      </header>
      {children}
    </section>
  );
}

/** The name of a group of fields, small and in capitals as the website's tables have them. */
export function Caption({ children, className }: { children: React.ReactNode; className?: string }) {
  return <h3 className={cn("text-[11px] font-semibold tracking-[0.1em] text-brand-300 uppercase", className)}>{children}</h3>;
}
