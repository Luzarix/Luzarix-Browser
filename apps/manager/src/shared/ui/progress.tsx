import { cn } from "@/shared/lib/cn";

/**
 * A thin bar in the brand's aurora gradient. `percent` moves smoothly (progress arrives several times a
 * second); `null` shows a running light while the share cannot be told.
 */
export function Progress({ percent, className }: { percent: number | null; className?: string }) {
  return (
    <div className={cn("relative h-1 overflow-hidden rounded-full bg-white/[0.08]", className)}>
      {percent === null ? (
        <span className="absolute inset-y-0 w-1/3 animate-progress-run rounded-full bg-[linear-gradient(90deg,transparent,var(--lx-blue-400),var(--lx-cyan),transparent)]" />
      ) : (
        <span
          style={{ width: `${Math.max(2, Math.min(100, percent))}%` }}
          className="absolute inset-y-0 left-0 rounded-full bg-[linear-gradient(90deg,var(--lx-blue-500),var(--lx-blue-400)_45%,var(--lx-cyan)_80%,var(--lx-violet))] shadow-[0_0_14px_rgba(91,140,255,.75)] transition-[width] duration-300 ease-linear"
        />
      )}
    </div>
  );
}
