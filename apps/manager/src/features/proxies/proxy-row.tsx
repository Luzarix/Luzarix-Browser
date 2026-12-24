import { LoaderCircle, Pencil, RefreshCw, Shuffle, Trash2 } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProxyInfo } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { flag, relativeTime } from "@/shared/lib/format";
import { proxyFailure } from "@/shared/lib/proxy-failure";
import { Button } from "@/shared/ui/button";
import { Chip } from "@/shared/ui/chip";

/** Fits the smallest window (960 px): the columns with their gaps take 822 px at least. */
export const PROXY_COLUMNS = "grid-cols-[minmax(132px,1.4fr)_70px_minmax(136px,1.6fr)_64px_48px_72px_96px_120px]";

export interface RowActions {
  check: (proxy: ProxyInfo) => void;
  label: (proxy: ProxyInfo) => void;
  rotate: (proxy: ProxyInfo) => void;
  remove: (proxy: ProxyInfo) => void;
}

function Exit({ proxy, checking }: { proxy: ProxyInfo; checking: boolean }) {
  const { t } = useI18n();
  const check = proxy.last_check;
  if (checking) {
    return <span className="flex items-center gap-1.5 text-text-3"><LoaderCircle className="size-3.5 animate-spin-slow" />{t("proxies.checking")}</span>;
  }
  if (!check) return <span className="text-text-3">{t("proxies.never_checked")}</span>;
  if (!check.ok) {
    return <span className="truncate text-danger" title={[proxyFailure(t, check), check.error].filter(Boolean).join(": ")}>{proxyFailure(t, check)}</span>;
  }
  if (!check.exit) return <span className="truncate text-text-2">{t("proxies.place_unknown")}</span>;
  const place = [check.exit.city, check.exit.country].filter(Boolean).join(", ");
  return (
    <span className="truncate" title={check.exit.ips.join(", ")}>
      {flag(check.exit.country)} {check.exit.ips[0]} <span className="text-text-3">· {place}</span>
    </span>
  );
}

/** One proxy: address, protocol, exit as last seen, latency, UDP, profiles using it, last check, actions. */
export function ProxyRow({ proxy, checking, actions }: { proxy: ProxyInfo; checking: boolean; actions: RowActions }) {
  const { t, language } = useI18n();
  const check = proxy.last_check;
  const when = check ? relativeTime(check.checked_at, language) : null;
  return (
    <div role="row" data-id={proxy.id} className={cn("grid items-center gap-3 border-b border-white/[0.06] px-4 py-2 text-[13px] transition-colors duration-150 [content-visibility:auto] hover:bg-[linear-gradient(90deg,rgba(91,140,255,.18),rgba(91,140,255,.05))]", PROXY_COLUMNS)}>
      <span className="flex min-w-0 flex-col">
        <span className="truncate font-medium">{proxy.name ?? `${proxy.host}:${proxy.port}`}</span>
        {proxy.name && <span className="truncate text-[12px] text-text-3">{proxy.host}:{proxy.port}</span>}
        {!!proxy.tags?.length && (
          <span className="mt-0.5 flex min-w-0 gap-1">
            {proxy.tags.map((tag) => <Chip key={tag} className="min-w-0"><span className="truncate">{tag}</span></Chip>)}
          </span>
        )}
      </span>
      <Chip className="w-fit uppercase">{proxy.protocol}</Chip>
      <Exit proxy={proxy} checking={checking} />
      <span className="text-text-2">{check?.ok && check.latency_ms !== undefined ? t("proxies.milliseconds", { count: check.latency_ms }) : "—"}</span>
      <span>{check?.ok && check.exit ? (check.exit.udp ? <Chip tone="success">UDP</Chip> : <Chip>TCP</Chip>) : "—"}</span>
      <span className="text-text-2">{proxy.used_by}</span>
      <span className="truncate text-text-3">{when ?? "—"}</span>
      <span className="flex justify-end gap-0.5 [&_button]:size-7">
        <Button variant="ghost" size="icon-sm" title={t("proxies.check")} aria-label={t("proxies.check")} disabled={checking} onClick={() => actions.check(proxy)}><RefreshCw /></Button>
        {proxy.rotate_url && (
          <Button variant="ghost" size="icon-sm" title={t("proxies.rotate")} aria-label={t("proxies.rotate")} disabled={checking} onClick={() => actions.rotate(proxy)}><Shuffle /></Button>
        )}
        <Button variant="ghost" size="icon-sm" title={t("proxies.label_title")} aria-label={t("proxies.label_title")} onClick={() => actions.label(proxy)}><Pencil /></Button>
        <Button variant="ghost" size="icon-sm" className="hover:text-danger" title={t("proxies.delete")} aria-label={t("proxies.delete")} onClick={() => actions.remove(proxy)}><Trash2 /></Button>
      </span>
    </div>
  );
}
