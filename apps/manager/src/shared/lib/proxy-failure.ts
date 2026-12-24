import type { ProxyCheck } from "@/shared/api/types";

/** What is wrong with a proxy, in the window's language. Checks of older versions have no reason. */
export function proxyFailure(t: (key: string) => string, check: ProxyCheck): string {
  return t(check.reason ? `proxies.failed_${check.reason}` : "proxies.failed");
}
