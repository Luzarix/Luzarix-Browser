import { useI18n } from "@/i18n/i18n";
import type { ValidationReport } from "@/shared/api/types";
import type { Hue } from "@/shared/ui/icon-plate";

const RADIUS = 20;
const ROUND = 2 * Math.PI * RADIUS;

function hueOf({ score, findings }: ValidationReport): Hue {
  if (findings.some((finding) => finding.level === "error")) return "danger";
  return score >= 90 ? "success" : "warning";
}

/** How well the values of a fingerprint fit each other: the share as a ring, its colour the verdict. */
function ScoreRing({ report }: { report: ValidationReport | null | undefined }) {
  const score = report?.score ?? 0;
  return (
    <span data-hue={report ? hueOf(report) : undefined} aria-hidden className="relative grid size-12 shrink-0 place-items-center">
      <svg viewBox="0 0 48 48" className="absolute inset-0 -rotate-90 fill-none">
        <circle cx="24" cy="24" r={RADIUS} strokeWidth="4" className="stroke-white/10" />
        {report && <circle cx="24" cy="24" r={RADIUS} strokeWidth="4" strokeLinecap="round" strokeDasharray={ROUND} strokeDashoffset={ROUND * (1 - score / 100)} className="stroke-(--hue-ink)" />}
      </svg>
      <span className="text-[14px] font-semibold tracking-[-0.02em] tabular-nums">{report ? score : "…"}</span>
    </span>
  );
}

/** The head of a fingerprint: the ring, the verdict in words, how many values are fixed by hand. */
export function ScoreHead({ title, report, locks }: { title: string; report: ValidationReport | null | undefined; locks: number }) {
  const { t, tp } = useI18n();
  return (
    <div className="flex min-w-0 items-center gap-3">
      <ScoreRing report={report} />
      <div className="flex min-w-0 flex-col gap-0.5">
        <h3 className="truncate text-[14px] font-semibold tracking-[-0.01em]">{title}</h3>
        <p className="text-[12px] text-text-2">{report ? t("preview.score", { score: report.score }) : t("preview.checking")}</p>
        <p className="text-[12px] text-text-3">{locks > 0 ? tp("editor.fixed", locks) : t("editor.all_auto")}</p>
      </div>
    </div>
  );
}
