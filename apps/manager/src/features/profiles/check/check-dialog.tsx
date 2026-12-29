import { CircleX, ExternalLink, LoaderCircle, Network, RefreshCw, ShieldCheck, TriangleAlert } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProxyInfo } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { ErrorLine } from "@/shared/ui/error-line";
import { relativeTime } from "@/shared/lib/format";
import { proxyFailure } from "@/shared/lib/proxy-failure";
import { Button } from "@/shared/ui/button";
import { Card } from "@/shared/ui/card";
import { Dialog } from "@/shared/ui/dialog";
import { IconPlate, type Hue } from "@/shared/ui/icon-plate";
import { FindingLines } from "../editor/fingerprint-tab";
import { TorNotice } from "../route/tor-fields";
import { LeaksCard } from "./leaks-card";
import { useCheck, type CheckState } from "./use-check";
import { CHECK_SITES, verdictOf, type Verdict } from "./verdict";

const LOOK: Record<Verdict, { hue: Hue; icon: React.ComponentType }> = {
  ready: { hue: "success", icon: ShieldCheck },
  warnings: { hue: "warning", icon: TriangleAlert },
  problems: { hue: "danger", icon: CircleX },
};

function ProxyLine({ proxy }: { proxy: ProxyInfo }) {
  const { t, language } = useI18n();
  const check = proxy.last_check;
  if (!check) return <p className="text-[13px] text-warning">{t("check.not_checked")}</p>;
  if (!check.ok) return <p className="text-[13px] text-danger">{t("check.proxy_failed", { reason: proxyFailure(t, check) })}</p>;
  const exit = check.exit;
  const place = exit ? [exit.ips[0], exit.country, exit.city].filter(Boolean).join(" · ") : t("proxies.place_unknown");
  return (
    <p data-testid="check-exit" className="text-[13px]">
      {t("check.exit", { place, latency: check.latency_ms ?? "?", udp: exit?.udp ? t("check.udp_yes") : t("check.udp_no") })}
      <span className="ml-2 text-text-3">{relativeTime(check.checked_at, language)}</span>
    </p>
  );
}

/** Where the profile left the Tor network last. */
function TorLine({ state }: { state: CheckState }) {
  const { t } = useI18n();
  const exit = state.info?.state.resolved?.exit;
  const place = exit && [exit.ips[0], exit.country, exit.city].filter(Boolean).join(" · ");
  return (
    <>
      <p data-testid="check-exit" className="text-[13px]">{place ? t("check.tor_exit", { place }) : t("tor.exit_unknown")}</p>
      <TorNotice />
    </>
  );
}

function NetworkCard({ state }: { state: CheckState }) {
  const { t } = useI18n();
  const proxy = state.proxy;
  const recheck = proxy && (
    <Button size="sm" variant="secondary" disabled={state.checking} onClick={() => void state.recheck()}>
      <RefreshCw className={cn(state.checking && "animate-spin-slow")} />{t("check.recheck")}
    </Button>
  );
  return (
    <Card flat icon={Network} title={t("check.network")} action={recheck}>
      {proxy ? <ProxyLine proxy={proxy} /> : state.info?.profile.network.tor ? <TorLine state={state} /> : <p className="text-[13px] text-text-2">{t("check.direct")}</p>}
    </Card>
  );
}

function SitesCard({ state }: { state: CheckState }) {
  const { t } = useI18n();
  return (
    <Card flat icon={ExternalLink} title={t("check.sites")}>
      <div className="flex flex-wrap gap-2">
        {CHECK_SITES.map((site) => (
          <Button key={site.url} size="sm" variant="secondary" disabled={!state.running} onClick={() => void state.open(site.url)}>{site.name}</Button>
        ))}
      </div>
      <p className="text-[12px] text-text-3">{state.running ? t("check.sites_hint") : t("check.sites_stopped")}</p>
    </Card>
  );
}

/** The verdict in one glance: its colour, its word, what it means and what the validator found. */
function VerdictCard({ state }: { state: CheckState }) {
  const { t } = useI18n();
  const verdict = verdictOf(state.report, !!state.proxy, state.proxy?.last_check, state.leaks);
  const { hue, icon: Icon } = LOOK[verdict];
  const findings = state.report?.findings ?? [];
  return (
    <section data-hue={hue} className="lx-lit flex flex-col gap-3 rounded-[16px] p-4">
      <div className="flex items-start gap-3.5">
        <IconPlate size="md" className="size-11 rounded-[13px]"><Icon /></IconPlate>
        <div className="flex min-w-0 flex-1 flex-col gap-0.5">
          <h3 data-testid="check-verdict" className="text-[15px] font-semibold text-(--hue-ink)">{t(`check.verdict_${verdict}`)}</h3>
          <p className="text-[13px] text-text-2">{t(verdict === "ready" && !state.proxy ? "check.summary_ready_direct" : `check.summary_${verdict}`)}</p>
        </div>
        {state.report && <span className="shrink-0 text-[12px] text-text-2">{t("preview.score", { score: state.report.score })}</span>}
      </div>
      {findings.length > 0 && <div className="flex flex-col gap-1.5 border-t border-white/[0.09] pt-3"><FindingLines findings={findings} /></div>}
    </section>
  );
}

function Body({ state }: { state: CheckState }) {
  if (!state.info) {
    if (state.error) return <ErrorLine error={state.error} className="text-[13px]" />;
    return <div className="flex justify-center py-10"><LoaderCircle className="size-5 animate-spin-slow text-text-3" /></div>;
  }
  return (
    <div className="flex flex-col gap-3">
      <VerdictCard state={state} />
      <NetworkCard state={state} />
      <LeaksCard state={state} />
      <SitesCard state={state} />
      {state.error && <ErrorLine error={state.error} />}
    </div>
  );
}

/** The Check screen of one profile: the validator's verdict in plain words, the proxy's exit,
 * the leak check and outside check pages in the running profile on request. */
export function CheckDialog({ id, onClose }: { id: string | null; onClose: () => void }) {
  const { t } = useI18n();
  const state = useCheck(id);
  return (
    <Dialog open={id !== null} onOpenChange={(open) => !open && onClose()} icon={ShieldCheck} title={state.info?.profile.name ?? t("check.title")}
      description={t("check.description")} className="w-[min(640px,94vw)]">
      <Body state={state} />
    </Dialog>
  );
}
