import * as React from "react";
import { ChevronRight } from "lucide-react";
import { cn } from "@/shared/lib/cn";

/** A line that opens what is seldom needed under it. */
export function Disclosure({ label, children }: { label: string; children: React.ReactNode }) {
  const [open, setOpen] = React.useState(false);
  return (
    <div className="flex flex-col gap-3">
      <button type="button" aria-expanded={open} onClick={() => setOpen(!open)}
        className="flex w-fit cursor-pointer items-center gap-1.5 rounded-full py-1 pr-3 text-[13px] font-medium text-text-2 outline-none transition-colors duration-100 hover:text-foreground focus-visible:shadow-glow">
        <ChevronRight className={cn("size-4 transition-transform duration-100 ease-lx", open && "rotate-90")} />
        {label}
      </button>
      {open && children}
    </div>
  );
}
