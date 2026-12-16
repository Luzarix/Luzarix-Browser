import icon from "@/assets/luzarix-icon.svg";
import { cn } from "@/shared/lib/cn";

/** The Luzarix app icon (a brand asset: see TRADEMARKS.md). */
export function Logo({ className }: { className?: string }) {
  return <img src={icon} alt="" draggable={false} className={cn("size-6 rounded-[7px]", className)} />;
}
