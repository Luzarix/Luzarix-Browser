import { cn } from "@/shared/lib/cn";

/**
 * A thin bar in the brand's aurora gradient. `percent` moves smoothly (progress arrives several times a
 * second); `null` shows a running light while the share cannot be told.
 */
export function Progress({ percent, className }: { percent: number | null; className?: string }) {
  return (
    <div className={cn("relative h-1.5 overflow-hidden rounded-full bg-ink/60", className)}>
      {percent === null ? (
        <span className="absolute inset-y-0 w-1/3 animate-progress-run rounded-full bg-[linear-gradient(90deg,transparent,var(--lx-blue-400),var(--lx-cyan),transparent)]" />
      ) : (
        <span
          style={{ transform: `translateX(${Math.max(2, Math.min(100, percent)) - 100}%)` }}
          className="absolute inset-0 rounded-full bg-[linear-gradient(90deg,var(--lx-blue-500),var(--lx-blue-400)_55%,var(--lx-cyan))] transition-transform duration-300 ease-linear"
        />
      )}
    </div>
  );
}
