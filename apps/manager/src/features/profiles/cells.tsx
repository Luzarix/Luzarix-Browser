import { Command, Globe, TriangleAlert, Waypoints } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { OsName, ProfileRow, ProxyInfo, RunStatus } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { proxyFailure } from "@/shared/lib/proxy-failure";
import { Chip, type ChipTone } from "@/shared/ui/chip";
import { Flag } from "@/shared/ui/flag";
import { HostPort } from "@/shared/ui/host-port";

const STATUS_LOOK: Record<Exclude<RunStatus, "stopped">, { tone: ChipTone; dot: string }> = {
  starting: { tone: "warning", dot: "bg-warning animate-pulse-soft" },
  running: { tone: "success", dot: "bg-success" },
  stopping: { tone: "warning", dot: "bg-warning animate-pulse-soft" },
  crashed: { tone: "danger", dot: "bg-danger" },
};

/** The run status: a lit chip for a profile something happens with, quiet words for one that rests. */
export function StatusCell({ row }: { row: ProfileRow }) {
  const { t } = useI18n();
  if (row.status === "stopped") {
    return (
      <span title={row.error} className="inline-flex min-w-0 items-center gap-1.5 text-[12.5px] text-text-2">
        <span className="size-[7px] shrink-0 rounded-full border border-text-3" />
        <span className="truncate">{t(row.transferred ? "status.transferred" : "status.stopped")}</span>
      </span>
    );
  }
  const { tone, dot } = STATUS_LOOK[row.status];
  return (
    <Chip tone={tone} title={row.error} className="-ml-[9px] w-fit gap-1.5 px-2">
      <span className={cn("size-[7px] shrink-0 rounded-full", dot)} />
      <span className="truncate">{t(row.waiting_for ? "status.waiting" : `status.${row.status}`)}</span>
    </Chip>
  );
}

function WindowsMark({ className }: { className?: string }) {
  return (
    <svg viewBox="0 0 16 16" aria-hidden className={className} fill="currentColor">
      <rect x="1" y="1" width="6.5" height="6.5" rx="1" />
      <rect x="8.5" y="1" width="6.5" height="6.5" rx="1" />
      <rect x="1" y="8.5" width="6.5" height="6.5" rx="1" />
      <rect x="8.5" y="8.5" width="6.5" height="6.5" rx="1" />
    </svg>
  );
}

/** The profile's system; only its mark where the table is narrow. */
export function OsCell({ os, named }: { os: OsName; named: boolean }) {
  const { t } = useI18n();
  const Mark = os === "windows" ? WindowsMark : Command;
  return (
    <span title={t(`os.${os}`)} className="inline-flex items-center gap-2 text-[13px] text-text-2">
      <Mark className="size-3.5 shrink-0 text-brand-300" />
      <span className={cn(!named && "sr-only")}>{t(`os.${os}`)}</span>
    </span>
  );
}

/** The proxy's name, or its address. */
function ProxyName({ proxy }: { proxy: ProxyInfo }) {
  return proxy.name ? <span className="truncate">{proxy.name}</span> : <HostPort host={proxy.host} port={proxy.port} />;
}

/** The profile's proxy: where it comes out and how fast when it works, otherwise which one it is and what is wrong. */
export function ProxyCell({ id, proxy }: { id?: string; proxy?: ProxyInfo }) {
  const { t } = useI18n();
  if (!id) return <span className="text-[12.5px] text-text-3">{t("proxy.none")}</span>;
  if (!proxy) return <Chip tone="warning">{t("proxy.unknown")}</Chip>;
  const check = proxy.last_check;
  const address = proxy.name ?? `${proxy.host}:${proxy.port}`;
  if (check && !check.ok) {
    const failure = proxyFailure(t, check);
    return (
      <span title={`${address}: ${failure}`} className="flex min-w-0 items-center gap-2 text-danger">
        <TriangleAlert className="size-4 shrink-0" />
        <span className="flex min-w-0 flex-col">
          <span className="flex min-w-0 text-[13px] leading-[17px]"><ProxyName proxy={proxy} /></span>
          <span className="truncate text-[11.5px] leading-[15px] text-text-2">{failure}</span>
        </span>
      </span>
    );
  }
  const country = check?.exit?.country ?? "";
  const place = [country, check?.exit?.city].filter(Boolean).join(" · ");
  return (
    <span title={check ? address : `${address}: ${t("proxy.unchecked")}`} className="flex min-w-0 items-center gap-2 text-[13px]">
      {country ? <Flag country={country} className="text-[16px]" /> : <Globe className="size-4 shrink-0 text-text-3" />}
      {place ? <span className="truncate">{place}</span> : <ProxyName proxy={proxy} />}
      {check?.latency_ms !== undefined && <span className="shrink-0 text-[12px] text-text-3 tabular-nums">{t("proxies.milliseconds", { count: check.latency_ms })}</span>}
    </span>
  );
}

/** A profile that goes through Tor: the country it leaves in, as far as that is known. */
export function TorCell({ tor }: { tor: NonNullable<ProfileRow["tor"]> }) {
  const { t } = useI18n();
  const country = tor.exit ?? tor.country;
  return (
    <span title={t("tor.cell_hint")} className="flex min-w-0 items-center gap-2 text-[13px]">
      {country ? <Flag country={country} className="text-[16px]" /> : <Waypoints className="size-4 shrink-0 text-text-3" />}
      <span className="truncate">{["Tor", country].filter(Boolean).join(" · ")}</span>
    </span>
  );
}

export function TagsCell({ tags }: { tags?: string[] }) {
  if (!tags || tags.length === 0) return null;
  return (
    <span className="flex min-w-0 items-center gap-1">
      {tags.slice(0, 2).map((tag) => (
        <Chip key={tag} className="min-w-0">
          <span className="truncate">{tag}</span>
        </Chip>
      ))}
      {tags.length > 2 && <span className="text-[12px] text-text-3">+{tags.length - 2}</span>}
    </span>
  );
}
