import { Globe, LoaderCircle, Pencil, RefreshCw, Shuffle, Trash2, TriangleAlert } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { EXIT_SYSTEMS } from "@/shared/api/proxy-types";
import type { ProxyInfo } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { relativeTime } from "@/shared/lib/format";
import { movesByItself } from "@/shared/lib/proxy-moves";
import { proxyFailure } from "@/shared/lib/proxy-failure";
import { Button } from "@/shared/ui/button";
import { Chip } from "@/shared/ui/chip";
import { Flag } from "@/shared/ui/flag";
import { HostPort } from "@/shared/ui/host-port";
import { IconPlate } from "@/shared/ui/icon-plate";

/** Fits the smallest window (960 px): the columns with their gaps take 830 px at least. */
export const PROXY_COLUMNS = "grid-cols-[minmax(132px,1.4fr)_70px_minmax(136px,1.6fr)_64px_48px_72px_96px_120px]";

export interface RowActions {
  check: (proxy: ProxyInfo) => void;
  label: (proxy: ProxyInfo) => void;
  rotate: (proxy: ProxyInfo) => void;
  remove: (proxy: ProxyInfo) => void;
}

/** Where the proxy comes out: the flag of the country, the address, the place, the system sites see. */
function Exit({ proxy, checking }: { proxy: ProxyInfo; checking: boolean }) {
  const { t } = useI18n();
  const check = proxy.last_check;
  if (checking) {
    return <span className="flex items-center gap-1.5 text-text-2"><LoaderCircle className="size-3.5 animate-spin-slow" />{t("proxies.checking")}</span>;
  }
  if (!check) return <span className="text-text-3">{t("proxies.never_checked")}</span>;
  if (!check.ok) {
    return (
      <span className="flex min-w-0 items-center gap-2 leading-4 text-danger" title={[proxyFailure(t, check), check.error].filter(Boolean).join(": ")}>
        <TriangleAlert className="size-4 shrink-0" /><span className="line-clamp-2">{proxyFailure(t, check)}</span>
      </span>
    );
  }
  if (!check.exit) return <span className="truncate text-text-2">{t("proxies.place_unknown")}</span>;
  const place = [[check.exit.city, check.exit.country].filter(Boolean).join(", "), check.system && EXIT_SYSTEMS[check.system]].filter(Boolean).join(" · ");
  const moves = movesByItself(check);
  return (
    <span className="flex min-w-0 items-center gap-2" title={check.exit.ips.join(", ")}>
      {check.exit.country && <Flag country={check.exit.country} className="text-[16px] min-[1100px]:hidden" />}
      <span className="flex min-w-0 flex-col">
        <span className="flex min-w-0 items-center gap-1.5">
          <span className="truncate">{check.exit.ips[0]}</span>
          {moves && <Chip tone="warning" className="shrink-0" title={t("proxies.moves_hint", { minutes: moves })}>{t("proxies.moves")}</Chip>}
        </span>
        {place && <span className="truncate text-[12px] text-text-2" title={check.system && t("proxies.system_hint", { system: EXIT_SYSTEMS[check.system] })}>{place}</span>}
      </span>
    </span>
  );
}

/** The country the proxy comes out in, a globe until it is known; in a narrow window the flag stands with the exit. */
function Tile({ proxy }: { proxy: ProxyInfo }) {
  const country = proxy.last_check?.ok ? proxy.last_check.exit?.country : undefined;
  return <IconPlate size="md" className="hidden bg-white/[0.06] text-text-3 min-[1100px]:grid">{country ? <Flag country={country} className="text-[18px]" /> : <Globe />}</IconPlate>;
}

/** One proxy: address, protocol, exit as last seen, latency, UDP, profiles using it, last check, actions. */
export function ProxyRow({ proxy, checking, actions }: { proxy: ProxyInfo; checking: boolean; actions: RowActions }) {
  const { t, language } = useI18n();
  const check = proxy.last_check;
  const when = check ? relativeTime(check.checked_at, language) : null;
  return (
    <div role="row" data-id={proxy.id} className={cn("grid min-h-14 items-center gap-3 border-b border-white/[0.055] px-5 py-2 text-[13px] [content-visibility:auto] [contain-intrinsic-height:56px] hover:bg-brand-400/[0.09]", PROXY_COLUMNS)}>
      <span className="flex min-w-0 items-center gap-3">
        <Tile proxy={proxy} />
        <span className="flex min-w-0 flex-col">
          <span className="flex min-w-0 text-[13.5px] font-medium">{proxy.name ? <span className="truncate">{proxy.name}</span> : <HostPort host={proxy.host} port={proxy.port} />}</span>
          {proxy.name && <span className="flex min-w-0 text-[12px] text-text-3"><HostPort host={proxy.host} port={proxy.port} /></span>}
          {!!proxy.tags?.length && (
            <span className="mt-0.5 flex min-w-0 gap-1">
              {proxy.tags.map((tag) => <Chip key={tag} className="min-w-0"><span className="truncate">{tag}</span></Chip>)}
            </span>
          )}
        </span>
      </span>
      <Chip className="w-fit px-2 text-[11px] uppercase">{proxy.protocol}</Chip>
      <Exit proxy={proxy} checking={checking} />
      <span className="text-text-2 tabular-nums">{check?.ok && check.latency_ms !== undefined ? t("proxies.milliseconds", { count: check.latency_ms }) : "—"}</span>
      <span>{check?.ok && check.exit ? (check.exit.udp ? <Chip tone="success">UDP</Chip> : <Chip>TCP</Chip>) : "—"}</span>
      <span className="text-text-2 tabular-nums">{proxy.used_by}</span>
      <span className="truncate text-[12.5px] text-text-2">{when ?? "—"}</span>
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
