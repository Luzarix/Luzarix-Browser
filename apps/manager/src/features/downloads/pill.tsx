import type * as React from "react";
import { CircleAlert, CircleCheck, Compass, Download, PackageOpen, RefreshCw, TriangleAlert } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { megabytes, type Standing } from "./standing";

const ICONS: Record<Standing["kind"], React.ComponentType<{ className?: string }>> = {
  engine: Download, unpacking: PackageOpen, looking: Compass, failed: CircleAlert, missing: TriangleAlert, arrived: CircleCheck,
  program: Download, available: RefreshCw, ready: CircleCheck, rest: Compass,
};

/** "Engine 43%", "Chromium 158", "The engine did not arrive": a few words. */
function useWords({ kind, percent, version }: Standing): string {
  const { t } = useI18n();
  const under = percent !== undefined && percent !== null;
  return t(under ? `downloads.pill_${kind}_percent` : `downloads.pill_${kind}`, { percent: percent ?? 0, version: kind === "rest" ? (version?.split(".")[0] ?? "") : (version ?? "") });
}

/** The thin line along the foot of the pill: how much is done, or a running light while that cannot be told. Each kind of
 * work has a line of its own: it never runs backwards. */
function Line({ percent }: { percent: number | null }) {
  return (
    <span aria-hidden className="absolute inset-x-0 bottom-0 h-[2px] overflow-hidden bg-white/10">
      {percent === null
        ? <span className="absolute inset-y-0 w-1/3 animate-progress-run bg-[linear-gradient(90deg,transparent,var(--lx-cyan),transparent)]" />
        : <span style={{ transform: `translateX(${percent - 100}%)` }} className="absolute inset-0 bg-[linear-gradient(90deg,var(--lx-blue-500),var(--lx-cyan))] transition-transform duration-300 ease-linear" />}
    </span>
  );
}

/** What the engine and the program's update are at, in the title bar. */
export function Pill({ standing, className, ...props }: { standing: Standing } & React.ComponentProps<"button">) {
  const { t, language } = useI18n();
  const { kind, hue, percent, amount } = standing;
  const Icon = ICONS[kind];
  const words = useWords(standing);
  return (
    <button type="button" data-testid="downloads" data-standing={kind} data-hue={hue} {...props}
      className={cn(
        "relative flex h-6 shrink-0 cursor-pointer items-center gap-1.5 overflow-hidden rounded-full border px-2.5 text-[12px] whitespace-nowrap tabular-nums outline-none transition-colors duration-100 focus-visible:shadow-glow",
        hue ? "border-(--hue-ink)/35 bg-(--hue-plate) text-foreground hover:border-(--hue-ink)/70" : "border-white/10 bg-white/[0.045] text-text-2 hover:border-white/20 hover:text-foreground",
        className,
      )}>
      <Icon className={cn("size-3.5 shrink-0", hue ? "text-(--hue-ink)" : "text-text-3")} />
      <span role="status">{words}</span>
      {amount?.total && <span className="hidden text-text-2 min-[1100px]:inline">{t("downloads.amount", { done: megabytes(amount.done, language), total: megabytes(amount.total, language) })}</span>}
      {percent !== undefined && <Line key={kind} percent={percent} />}
    </button>
  );
}
