import type { ExitSystem, ProxyCheck } from "@/shared/api/types";
import { movesByItself } from "./proxy-moves";

/** What tells a site that a computer's connection does not come from its own home line. */
export type Telltale = "system" | "udp" | "moves";

/** What the last check of a proxy found that a site can recognise it by, for a profile of this system; what is not known is not told. */
export function telltales(check: ProxyCheck, own: ExitSystem = "windows"): Telltale[] {
  const found: Telltale[] = [];
  if (check.system && check.system !== own) found.push("system");
  if (check.exit && !check.exit.udp) found.push("udp");
  if (movesByItself(check) !== null) found.push("moves");
  return found;
}

/** Whether sites see the proxy as an ordinary home line: it works, everything about it is known, and nothing gives it away. */
export function looksLikeHome(check: ProxyCheck | undefined, own: ExitSystem = "windows"): boolean {
  return !!check?.ok && !!check.exit && check.system === own && telltales(check, own).length === 0;
}
