import { cn } from "@/shared/lib/cn";
import { flag } from "@/shared/lib/format";

/** The real flag of a country (`GB`), drawn from the window's own flag font: Windows has no flags. */
export function Flag({ country, className }: { country: string; className?: string }) {
  return <span aria-hidden className={cn("shrink-0 leading-none", className)}>{flag(country)}</span>;
}
