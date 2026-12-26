import { EXIT_SYSTEMS } from "@/shared/api/proxy-types";
import type { ProxyCheck, ProxyInfo } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { telltales } from "@/shared/lib/proxy-home";
import type { Choice } from "@/shared/ui/choice-list";

/** Grey: never checked; green: works; yellow: works, but sites can recognise it; red: does not work. */
function Health({ check }: { check: ProxyCheck | undefined }) {
  const working = check?.ok && (telltales(check).length > 0 ? "bg-warning" : "bg-success");
  const tone = check === undefined ? "bg-text-3/60" : working || "bg-danger";
  return <span className={cn("size-1.5 rounded-full", tone)} />;
}

/** The proxies as choices of a dropdown: how each did last time, its name or address, country, the system sites see and type. */
export function proxyChoices(proxies: ProxyInfo[], none: string): Choice[] {
  const rows = proxies.map((proxy) => {
    const { ok, exit, system } = proxy.last_check ?? {};
    const seen = ok ? [exit?.country, system && EXIT_SYSTEMS[system]] : [];
    return {
      value: proxy.id,
      label: proxy.name ?? `${proxy.host}:${proxy.port}`,
      note: [...seen, proxy.protocol.toUpperCase()].filter(Boolean).join(" · "),
      icon: <Health check={proxy.last_check} />,
    };
  });
  return [{ value: "", label: none }, ...rows];
}
