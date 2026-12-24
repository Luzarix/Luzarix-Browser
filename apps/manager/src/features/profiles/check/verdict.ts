/** The Check screen's verdict in plain words, and the outside check sites it can open in the profile. */

import type { LeakReport, ProxyCheck, ValidationReport } from "@/shared/api/types";

export type Verdict = "ready" | "warnings" | "problems";

/** Problems: an error of the validator, a proxy that failed its last check, or a leak. Warnings: a warning of the
 * validator, a proxy never checked, or WebRTC with another address than the exit's. */
export function verdictOf(report: ValidationReport | null, hasProxy: boolean, check: ProxyCheck | undefined, leaks?: LeakReport | null): Verdict {
  const leaked = (verdict: string) => leaks?.findings.some((finding) => finding.verdict === verdict) ?? false;
  const count = (level: string) => report?.findings.filter((finding) => finding.level === level).length ?? 0;
  if (count("error") > 0 || (hasProxy && check && !check.ok) || leaked("leak")) return "problems";
  if (count("warning") > 0 || (hasProxy && !check) || leaked("differs")) return "warnings";
  return "ready";
}

/** Public pages that show what a browser gives away; opened only when the user asks. */
export const CHECK_SITES: { name: string; url: string }[] = [
  { name: "BrowserLeaks (WebRTC)", url: "https://browserleaks.com/webrtc" },
  { name: "CreepJS", url: "https://abrahamjuliot.github.io/creepjs/" },
  { name: "Pixelscan", url: "https://pixelscan.net/" },
  { name: "Whoer", url: "https://whoer.net/" },
];
