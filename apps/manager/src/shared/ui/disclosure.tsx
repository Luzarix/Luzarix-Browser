import * as React from "react";
import { ChevronRight } from "lucide-react";
import { cn } from "@/shared/lib/cn";

/** A line that opens what is seldom needed under it. */
export function Disclosure({ label, children }: { label: string; children: React.ReactNode }) {
  const [open, setOpen] = React.useState(false);
  return (
    <div className="flex flex-col gap-3">
      <button type="button" aria-expanded={open} onClick={() => setOpen(!open)}
        className="flex w-fit cursor-pointer items-center gap-1.5 text-[13px] text-text-2 transition-colors duration-150 hover:text-foreground">
        <ChevronRight className={cn("size-4 transition-transform duration-100 ease-lx", open && "rotate-90")} />
        {label}
      </button>
      {open && children}
    </div>
  );
}
