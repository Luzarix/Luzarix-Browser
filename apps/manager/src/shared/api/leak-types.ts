/** The leak check of a running profile (`profiles.check_leaks`). */

export type LeakVerdict = "ok" | "differs" | "leak" | "unknown";

export interface LeakFinding {
  check: "connections" | "webrtc" | "dns";
  verdict: LeakVerdict;
  /** Leaked or differing addresses, the name asked for. */
  values?: string[];
  /** Why there is no verdict. */
  reason?: string;
}

export interface LeakReport {
  checked_at: string;
  /** The addresses sites see now. */
  exit_ips: string[];
  findings: LeakFinding[];
}
