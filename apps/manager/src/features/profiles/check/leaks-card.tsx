import { CircleCheck, CircleHelp, Radar, ShieldCheck, TriangleAlert } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { LeakFinding, LeakVerdict } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { Button } from "@/shared/ui/button";
import { Card } from "@/shared/ui/card";
import type { CheckState } from "./use-check";

const NAME: Record<LeakFinding["check"], string> = { connections: "TCP / UDP", webrtc: "WebRTC", dns: "DNS" };
const TONE: Record<LeakVerdict, string> = { ok: "text-success", differs: "text-warning", leak: "text-danger", unknown: "text-text-3" };
const ICON: Record<LeakVerdict, typeof CircleCheck> = { ok: CircleCheck, differs: TriangleAlert, leak: TriangleAlert, unknown: CircleHelp };

function FindingLine({ finding }: { finding: LeakFinding }) {
  const { t } = useI18n();
  const Icon = ICON[finding.verdict];
  const text =
    finding.verdict === "unknown"
      ? t("check.leak_unknown", { check: NAME[finding.check], reason: finding.reason ?? "?" })
      : t(`check.leak_${finding.check}_${finding.verdict}`, { values: (finding.values ?? []).join(", ") });
  return (
    <p data-testid={`leak-${finding.check}`} data-verdict={finding.verdict} className="flex items-start gap-2 text-[13px]">
      <Icon className={cn("mt-0.5 size-3.5 shrink-0", TONE[finding.verdict])} />
      <span className="min-w-0 break-words">{text}</span>
    </p>
  );
}

/** Whether anything of the running profile goes past its route; run on request. */
export function LeaksCard({ state }: { state: CheckState }) {
  const { t } = useI18n();
  const hint = state.leaking ? "check.leaks_running" : state.running ? "check.leaks_hint" : "check.leaks_stopped";
  const run = (
    <Button data-testid="check-leaks" size="sm" variant="secondary" disabled={!state.running || state.leaking} onClick={() => void state.checkLeaks()}>
      <ShieldCheck className={cn(state.leaking && "animate-pulse-soft")} />{t(state.leaks ? "check.recheck" : "check.leaks_run")}
    </Button>
  );
  return (
    <Card flat icon={Radar} title={t("check.leaks")} action={run}>
      {state.leaks ? state.leaks.findings.map((finding) => <FindingLine key={finding.check} finding={finding} />) : <p className="text-[12px] text-text-3">{t(hint)}</p>}
    </Card>
  );
}
