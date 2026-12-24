import { Command } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { OsName, ProfileRow, ProxyInfo, RunStatus } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { flag } from "@/shared/lib/format";
import { proxyFailure } from "@/shared/lib/proxy-failure";
import { Chip } from "@/shared/ui/chip";

const STATUS_LOOK: Record<RunStatus, { dot: string; text: string }> = {
  stopped: { dot: "bg-text-3", text: "text-text-3" },
  starting: { dot: "bg-warning animate-pulse-soft", text: "text-warning" },
  running: { dot: "bg-success shadow-[0_0_0_3px_rgba(46,216,167,.22),0_0_12px_rgba(46,216,167,.95)]", text: "text-success" },
  stopping: { dot: "bg-warning animate-pulse-soft", text: "text-warning" },
  crashed: { dot: "bg-danger", text: "text-danger" },
};

/** The run status as a dot and a word; a running profile glows (glow is a state). */
export function StatusCell({ row }: { row: ProfileRow }) {
  const { t } = useI18n();
  const look = STATUS_LOOK[row.status];
  const label = row.transferred && row.status === "stopped" ? t("status.transferred") : t(`status.${row.status}`);
  return (
    <span title={row.error} className={cn("inline-flex min-w-0 items-center gap-2 text-[12px] font-medium", look.text)}>
      <span className={cn("size-2 shrink-0 rounded-full", look.dot)} />
      <span className="truncate">{label}</span>
    </span>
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

export function OsCell({ os }: { os: OsName }) {
  const { t } = useI18n();
  const Mark = os === "windows" ? WindowsMark : Command;
  return (
    <span className="inline-flex items-center gap-2 text-[13px] text-text-2">
      <Mark className="size-3.5 shrink-0 text-brand-300/90" />
      {t(`os.${os}`)}
    </span>
  );
}

/** The profile's proxy: exit country and latency when it works, otherwise its address and what is wrong. */
export function ProxyChip({ id, proxy }: { id?: string; proxy?: ProxyInfo }) {
  const { t } = useI18n();
  if (!id) return <span className="text-[12px] text-text-3">{t("proxy.none")}</span>;
  if (!proxy) return <Chip tone="warning">{t("proxy.unknown")}</Chip>;
  const check = proxy.last_check;
  const address = proxy.name ?? `${proxy.host}:${proxy.port}`;
  if (!check) return <Chip title={t("proxy.unchecked")}>{address}</Chip>;
  if (!check.ok) return <Chip tone="danger" title={proxyFailure(t, check)}>{address}</Chip>;
  const country = check.exit?.country ?? "";
  return (
    <Chip tone="success" title={address}>
      {country && <span className="shrink-0 text-[14px]">{flag(country)}</span>}
      <span className="truncate">{[country, check.exit?.city].filter(Boolean).join(" · ") || address}</span>
      {check.latency_ms !== undefined && <span className="text-text-3">{t("proxies.milliseconds", { count: check.latency_ms })}</span>}
    </Chip>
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
