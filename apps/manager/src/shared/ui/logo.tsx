import icon from "@icons/logo.svg";
import { cn } from "@/shared/lib/cn";

/** The program's icon, that of the build (`brand/README.md`). */
export function Logo({ className }: { className?: string }) {
  return <img src={icon} alt="" draggable={false} className={cn("size-6", className)} />;
}
