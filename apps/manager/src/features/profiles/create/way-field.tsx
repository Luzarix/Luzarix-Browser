import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import type { ProxyInfo } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { PROTOCOLS, proxyUrl, readProxyLines, type ProxyProtocol } from "@/shared/lib/proxy-lines";
import { Input, Line, TextArea } from "@/shared/ui/input";
import { Segmented } from "@/shared/ui/segmented";
import { Select } from "@/shared/ui/select";
import { proxyChoices } from "../proxy-choices";
import { TorFields } from "../route/tor-fields";
import { withSavedProxy, withTorCountry, type Form, type RouteSource } from "./form";

interface Props {
  form: Form;
  onChange: (patch: Partial<Form>) => void;
  proxies: ProxyInfo[];
}

const TYPES = PROTOCOLS.map((protocol) => ({ value: protocol, label: protocol.toUpperCase() }));

/** The type of proxies written without a scheme (`host:port:user:pass`). */
function ProtocolSelect({ value, onChange }: { value: ProxyProtocol; onChange: (protocol: ProxyProtocol) => void }) {
  const { t } = useI18n();
  return <Select aria-label={t("create.protocol")} value={value} choices={TYPES} onChange={onChange} className="w-[118px] shrink-0" />;
}

function OneProxy({ form, onChange }: Omit<Props, "proxies">) {
  const { t } = useI18n();
  const invalid = form.proxy.trim() !== "" && !proxyUrl(form.proxy, form.protocol);
  return (
    <>
      <div className="flex gap-2">
        <ProtocolSelect value={form.protocol} onChange={(protocol) => onChange({ protocol })} />
        <Input data-testid="create-proxy" autoFocus aria-label={t("create.proxy")} value={form.proxy} placeholder="host:port:user:pass"
          onChange={(event) => onChange({ proxy: event.target.value })} className="font-mono text-[13px]" />
      </div>
      <span className={cn("text-[12px]", invalid ? "text-danger" : "text-text-3")}>{t(invalid ? "create.proxy_invalid" : "create.proxy_hint")}</span>
    </>
  );
}

function ManyProxies({ form, onChange }: Omit<Props, "proxies">) {
  const { t, tp } = useI18n();
  const lines = React.useMemo(() => readProxyLines(form.proxies, form.protocol), [form.proxies, form.protocol]);
  return (
    <>
      <div className="flex items-center justify-between gap-3">
        <span className="text-[12px] text-text-3">{lines.urls.length > 0 ? tp("create.proxies_count", lines.urls.length) : t("create.proxies")}</span>
        <ProtocolSelect value={form.protocol} onChange={(protocol) => onChange({ protocol })} />
      </div>
      <TextArea mono autoFocus value={form.proxies} rows={4} spellCheck={false} aria-label={t("create.proxies")} placeholder={"http://user:pass@host:port\nhost:port:user:pass"}
        onChange={(event) => onChange({ proxies: event.target.value })} className="resize-none" />
      {lines.rejected.length > 0 && (
        <span className="text-[12px] text-warning">{t("create.proxies_rejected", { lines: lines.rejected.slice(0, 12).join(", ") })}</span>
      )}
    </>
  );
}

/** How the new profile reaches the internet: directly, through a proxy of the list or a new one (for many profiles:
 * several, given in turn), or through Tor. */
export function WayField({ form, onChange, proxies }: Props) {
  const { t } = useI18n();
  const sources: { value: RouteSource; label: string }[] = [
    { value: "none", label: t("route.direct") },
    { value: "saved", label: t("create.proxy_saved") },
    { value: "new", label: t("create.proxy_new") },
    { value: "tor", label: t("route.tor") },
  ];
  const choices = proxyChoices(proxies, "").slice(1);
  return (
    <Line label={t("route.title")} className="gap-2">
      <Segmented testId="create-route" value={form.routeSource} options={sources} onChange={(routeSource) => onChange({ routeSource })} />
      {form.routeSource === "saved" && (
        <Select testId="create-saved-proxy" aria-label={t("create.proxy")} value={form.savedProxy} choices={choices} disabled={choices.length === 0}
          placeholder={t(choices.length > 0 ? "create.proxy_choose" : "create.proxy_list_empty")} onChange={(id) => onChange(withSavedProxy(form, proxies, id))} />
      )}
      {form.routeSource === "new" && (form.mode === "bulk" ? <ManyProxies form={form} onChange={onChange} /> : <OneProxy form={form} onChange={onChange} />)}
      {form.routeSource === "tor" && <TorFields value={form.tor} onChange={(tor) => onChange(withTorCountry(form, tor))} />}
    </Line>
  );
}
