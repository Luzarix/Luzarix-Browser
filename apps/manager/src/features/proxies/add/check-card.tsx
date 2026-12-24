import * as React from "react";
import { CircleCheck, CircleX, LoaderCircle, ShieldCheck } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProxyCheck } from "@/shared/api/types";
import { errorText } from "@/shared/lib/error-text";
import { proxyFailure } from "@/shared/lib/proxy-failure";
import { Button } from "@/shared/ui/button";
import { Chip } from "@/shared/ui/chip";
import { ServiceSelect } from "../service-select";
import type { Checked, Single } from "./use-single";

function Works({ check }: { check: ProxyCheck }) {
  const { t } = useI18n();
  const place = [check.exit?.city, check.exit?.country].filter(Boolean).join(", ");
  return (
    <div className="flex min-w-0 flex-wrap items-center gap-1.5">
      <span className="mr-1 flex items-center gap-1.5 text-[13px] font-medium text-success"><CircleCheck className="size-4" />{t("proxies.works")}</span>
      {check.exit?.ips[0] && <Chip className="font-mono">{check.exit.ips[0]}</Chip>}
      <Chip>{place || t("proxies.no_place")}</Chip>
      {check.latency_ms !== undefined && <Chip>{t("proxies.milliseconds", { count: check.latency_ms })}</Chip>}
      {check.exit && <Chip tone={check.exit.udp ? "success" : "neutral"}>{check.exit.udp ? "UDP" : "TCP"}</Chip>}
    </div>
  );
}

function Failed({ title, detail }: { title: string; detail?: string }) {
  return (
    <div className="flex min-w-0 items-start gap-2 text-[13px]">
      <CircleX className="mt-px size-4 shrink-0 text-danger" />
      <span className="flex min-w-0 flex-col gap-0.5">
        <span className="font-medium text-danger">{title}</span>
        {detail && <span className="text-[12px] break-words text-text-3">{detail}</span>}
      </span>
    </div>
  );
}

function Outcome({ checked }: { checked: Checked }) {
  const { t } = useI18n();
  switch (checked.state) {
    case "none":
      return <p className="flex items-center gap-2 text-[12px] text-text-3"><ShieldCheck className="size-4 shrink-0" />{t("proxies.check_lead")}</p>;
    case "running":
      return <p className="flex items-center gap-2 text-[13px] text-text-2"><LoaderCircle className="size-4 animate-spin-slow" />{t("proxies.checking")}</p>;
    case "error":
      return <Failed title={errorText(t, checked.error)} />;
    case "done":
      return checked.check.ok ? <Works check={checked.check} /> : <Failed title={proxyFailure(t, checked.check)} detail={checked.check.error} />;
  }
}

/** Checks the proxy in the form before it is added: by which service, the button, and what came of it. */
export function CheckCard({ single, service, onService }: { single: Single; service: string; onService: (service: string) => void }) {
  const { t } = useI18n();
  const { state } = single.checked;
  const running = state === "running";
  const card = React.useRef<HTMLElement>(null);
  // In a low window the answer would come below the edge.
  React.useEffect(() => {
    if (state === "done" || state === "error") card.current?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }, [state]);
  return (
    <section ref={card} data-testid="proxy-check" data-state={state} className="flex flex-col gap-3 rounded-[12px] border border-white/[0.07] bg-surface-2/50 p-3">
      <div className="flex items-center gap-2">
        <span className="shrink-0 text-[12px] font-medium text-text-2">{t("proxies.service")}</span>
        <ServiceSelect value={service} onChange={onService} disabled={running} className="h-8 min-w-0 flex-1 text-[13px]" />
        <Button data-testid="proxy-check-now" size="sm" variant="secondary" disabled={!single.url || running} onClick={() => void single.check()}>{t("proxies.check")}</Button>
      </div>
      <Outcome checked={single.checked} />
    </section>
  );
}
