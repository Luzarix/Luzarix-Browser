import type { ProxyCheck } from "@/shared/api/types";

/** An address that lasted longer is taken for a home connection's: those get another one after a day or a restart. */
const LASTING_SECONDS = 6 * 3600;

/** After how many minutes (at least one) the proxy was seen to change its exit address by itself; null when it keeps it. */
export function movesByItself(check: ProxyCheck): number | null {
  const seconds = check.exit_lasts_s;
  return seconds === undefined || seconds >= LASTING_SECONDS ? null : Math.max(1, Math.round(seconds / 60));
}
