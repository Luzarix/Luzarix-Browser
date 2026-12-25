/** Proxies as the service reports them (`proxies.*`). */

/** The exit of a proxy as seen from the internet. */
export interface ProxyExit {
  ips: string[];
  country: string;
  city?: string;
  udp: boolean;
}

/** What went wrong with a proxy. */
export type ProxyFailure = "unreachable" | "auth" | "refused" | "protocol" | "resolve" | "no_exit";

/** The system of the device a proxy leaves by, as sites read it from the TCP handshake. */
export type ExitSystem = "windows" | "linux" | "apple";

export const EXIT_SYSTEMS: Record<ExitSystem, string> = { windows: "Windows", linux: "Linux / Android", apple: "macOS / iOS" };

export interface ProxyCheck {
  ok: boolean;
  checked_at: string;
  latency_ms?: number;
  /** Absent while the country database is not available. */
  exit?: ProxyExit;
  system?: ExitSystem;
  /** The proxy changes its exit address by itself: the longest the shortest-lived one can have lasted, in seconds. */
  exit_lasts_s?: number;
  reason?: ProxyFailure;
  error?: string;
}

export type ProxyProtocol = "http" | "https" | "socks4" | "socks4a" | "socks5";

export interface ProxyInfo {
  id: string;
  name?: string;
  protocol: ProxyProtocol;
  host: string;
  port: number;
  username?: string;
  used_by: number;
  tags?: string[];
  rotate_url?: string;
  last_check?: ProxyCheck;
}

/** `proxies.import`: what was added, and each rejected line's number (from 1) and reason. */
export interface ProxyImportResult {
  added: ProxyInfo[];
  skipped: { line: number; reason: string }[];
}
