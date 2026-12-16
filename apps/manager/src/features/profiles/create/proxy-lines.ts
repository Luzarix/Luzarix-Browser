/** Proxy lists as people paste them: one per line, as a URL or as `host:port[:user:password]`. Pure functions. */

export type ProxyProtocol = "http" | "https" | "socks4" | "socks5";

export const PROTOCOLS: ProxyProtocol[] = ["http", "https", "socks5", "socks4"];

/** The form `profiles.create` accepts (`ProxyUrl` of `lba/1`). */
const URL_FORM = /^(http|https|socks4|socks4a|socks5):\/\/([^@/\s]+@)?[^@/\s:]+:[0-9]{1,5}$/;

export interface ProxyLines {
  /** Lines read as proxy URLs, in order. */
  urls: string[];
  /** 1-based numbers of the lines that are not proxies. */
  rejected: number[];
}

function validPort(url: string): boolean {
  const port = Number(url.slice(url.lastIndexOf(":") + 1));
  return port >= 1 && port <= 65535;
}

/** One line as a proxy URL, or `null`. Lines without a scheme take `protocol`. */
export function proxyUrl(line: string, protocol: ProxyProtocol): string | null {
  const text = line.trim();
  if (text.includes("://")) return URL_FORM.test(text) && validPort(text) ? text : null;
  const parts = text.split(":");
  if (parts.length !== 2 && parts.length !== 4) return null;
  const [host, port, user, password] = parts;
  const auth = parts.length === 4 ? `${encodeURIComponent(user)}:${encodeURIComponent(password)}@` : "";
  const url = `${protocol}://${auth}${host}:${port}`;
  return URL_FORM.test(url) && validPort(url) ? url : null;
}

/** Every non-empty line, read with `proxyUrl`. */
export function readProxyLines(text: string, protocol: ProxyProtocol): ProxyLines {
  const urls: string[] = [];
  const rejected: number[] = [];
  text.split(/\r?\n/).forEach((line, index) => {
    if (line.trim() === "") return;
    const url = proxyUrl(line, protocol);
    if (url) urls.push(url);
    else rejected.push(index + 1);
  });
  return { urls, rejected };
}

/** Tags typed with commas: trimmed, empty ones and repeats dropped. */
export function readTags(text: string): string[] {
  return [...new Set(text.split(",").map((tag) => tag.trim()).filter(Boolean))];
}
