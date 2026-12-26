/** Search and state filter of the proxy list. Pure functions. */

import { EXIT_SYSTEMS } from "@/shared/api/proxy-types";
import type { ProxyInfo } from "@/shared/api/types";
import { looksLikeHome } from "@/shared/lib/proxy-home";

/** Every proxy, those that worked at the last check, those of them that look like a home line, or those that did not work. */
export type StateChoice = "all" | "working" | "home" | "failed";

export interface ProxyFilter {
  search: string;
  state: StateChoice;
}

export const NO_PROXY_FILTER: ProxyFilter = { search: "", state: "all" };

function inState(proxy: ProxyInfo, state: StateChoice): boolean {
  if (state === "home") return looksLikeHome(proxy.last_check);
  return state === "all" || (proxy.last_check !== undefined && proxy.last_check.ok === (state === "working"));
}

/** The proxies the table shows, in the order given. */
export function filterProxies(proxies: ProxyInfo[], { search, state }: ProxyFilter): ProxyInfo[] {
  const wanted = search.trim().toLowerCase();
  return proxies.filter((proxy) => {
    const { exit, system } = proxy.last_check ?? {};
    const text = [proxy.name, `${proxy.host}:${proxy.port}`, proxy.protocol, exit?.country, exit?.city, system && EXIT_SYSTEMS[system], ...(exit?.ips ?? []), ...(proxy.tags ?? [])].join(" ");
    return inState(proxy, state) && text.toLowerCase().includes(wanted);
  });
}

/** Whether a proxy with this address and user is in the list already. */
export function isListed(proxies: ProxyInfo[], address: { protocol: string; host: string; port: string; user: string }): boolean {
  return proxies.some((proxy) =>
    proxy.protocol === address.protocol && proxy.host.toLowerCase() === address.host.trim().toLowerCase() &&
    proxy.port === Number(address.port) && (proxy.username ?? "") === address.user);
}
