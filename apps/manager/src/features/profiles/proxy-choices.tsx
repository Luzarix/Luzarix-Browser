import type { ProxyInfo } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import type { Choice } from "@/shared/ui/choice-list";

function Health({ ok }: { ok: boolean | undefined }) {
  const tone = ok === undefined ? "bg-text-3/60" : ok ? "bg-success" : "bg-danger";
  return <span className={cn("size-1.5 rounded-full", tone)} />;
}

/** The proxies as choices of a dropdown: whether each worked last time, its name or address, country and type. */
export function proxyChoices(proxies: ProxyInfo[], none: string): Choice[] {
  const rows = proxies.map((proxy) => {
    const country = proxy.last_check?.ok ? proxy.last_check.exit?.country : undefined;
    return {
      value: proxy.id,
      label: proxy.name ?? `${proxy.host}:${proxy.port}`,
      note: [country, proxy.protocol.toUpperCase()].filter(Boolean).join(" · "),
      icon: <Health ok={proxy.last_check?.ok} />,
    };
  });
  return [{ value: "", label: none }, ...rows];
}
