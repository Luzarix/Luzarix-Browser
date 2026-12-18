import { ExternalLink, LoaderCircle, RefreshCw } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProxyInfo } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { errorText } from "@/shared/lib/error-text";
import { relativeTime } from "@/shared/lib/format";
import { Button } from "@/shared/ui/button";
import { Chip, type ChipTone } from "@/shared/ui/chip";
import { Dialog } from "@/shared/ui/dialog";
import { FindingLines } from "../editor/fingerprint-tab";
import { useCheck, type CheckState } from "./use-check";
import { CHECK_SITES, verdictOf, type Verdict } from "./verdict";

const CARD = "flex flex-col gap-2.5 rounded-[14px] border border-white/[0.07] bg-surface-2/50 p-4";
const TONE: Record<Verdict, ChipTone> = { ready: "success", warnings: "warning", problems: "danger" };

function Heading({ children }: { children: React.ReactNode }) {
  return <h4 className="text-[11px] font-semibold tracking-[0.08em] text-text-3 uppercase">{children}</h4>;
}

function ProxyLine({ proxy }: { proxy: ProxyInfo }) {
  const { t, language } = useI18n();
  const check = proxy.last_check;
  if (!check) return <p className="text-[13px] text-warning">{t("check.not_checked")}</p>;
  if (!check.ok) return <p className="text-[13px] text-danger">{t("check.proxy_failed", { error: check.error ?? "" })}</p>;
  const exit = check.exit;
  const place = exit ? [exit.ips[0], exit.country, exit.city].filter(Boolean).join(" · ") : "";
  return (
    <p data-testid="check-exit" className="text-[13px]">
      {t("check.exit", { place, latency: check.latency_ms ?? "?", udp: exit?.udp ? t("check.udp_yes") : t("check.udp_no") })}
      <span className="ml-2 text-text-3">{relativeTime(check.checked_at, language)}</span>
    </p>
  );
}

function NetworkCard({ state }: { state: CheckState }) {
  const { t } = useI18n();
  const proxy = state.proxy;
  return (
    <section className={CARD}>
      <header className="flex items-center gap-2">
        <Heading>{t("check.network")}</Heading>
        {proxy && (
          <Button size="sm" variant="secondary" className="ml-auto h-7" disabled={state.checking} onClick={() => void state.recheck()}>
            <RefreshCw className={cn(state.checking && "animate-spin-slow")} />{t("check.recheck")}
          </Button>
        )}
      </header>
      {proxy ? <ProxyLine proxy={proxy} /> : <p className="text-[13px] text-text-2">{t("check.direct")}</p>}
    </section>
  );
}

function SitesCard({ state }: { state: CheckState }) {
  const { t } = useI18n();
  return (
    <section className={CARD}>
      <Heading>{t("check.sites")}</Heading>
      <p className="text-[12px] text-text-3">{state.running ? t("check.sites_hint") : t("check.sites_stopped")}</p>
      <div className="flex flex-wrap gap-2">
        {CHECK_SITES.map((site) => (
          <Button key={site.url} size="sm" variant="secondary" className="h-8" disabled={!state.running} onClick={() => void state.open(site.url)}>
            <ExternalLink />{site.name}
          </Button>
        ))}
      </div>
    </section>
  );
}

function Body({ state }: { state: CheckState }) {
  const { t } = useI18n();
  if (!state.info) {
    if (state.error) return <p className="text-[13px] text-warning">{errorText(t, state.error)}</p>;
    return <div className="flex justify-center py-10"><LoaderCircle className="size-5 animate-spin-slow text-text-3" /></div>;
  }
  const verdict = verdictOf(state.report, !!state.proxy, state.proxy?.last_check);
  const findings = state.report?.findings ?? [];
  return (
    <div className="flex flex-col gap-4">
      <section className={CARD}>
        <header className="flex items-center gap-2">
          <Chip data-testid="check-verdict" tone={TONE[verdict]}>{t(`check.verdict_${verdict}`)}</Chip>
          {state.report && <span className="text-[12px] text-text-3">{t("preview.score", { score: state.report.score })}</span>}
        </header>
        <p className="text-[13px] text-text-2">{t(verdict === "ready" && !state.proxy ? "check.summary_ready_direct" : `check.summary_${verdict}`)}</p>
        {findings.length > 0 && <div className="flex flex-col gap-1.5"><FindingLines findings={findings} /></div>}
      </section>
      <NetworkCard state={state} />
      <SitesCard state={state} />
      {state.error && <p className="text-[12px] text-warning">{errorText(t, state.error)}</p>}
    </div>
  );
}

/** The Check screen of one profile (plan §11.2 item 6): the validator's verdict in plain words, the proxy's exit,
 * and outside check pages opened in the running profile on request. */
export function CheckDialog({ id, onClose }: { id: string | null; onClose: () => void }) {
  const { t } = useI18n();
  const state = useCheck(id);
  return (
    <Dialog open={id !== null} onOpenChange={(open) => !open && onClose()} title={state.info?.profile.name ?? t("check.title")}
      description={t("check.description")} className="w-[min(640px,94vw)]">
      <Body state={state} />
    </Dialog>
  );
}
