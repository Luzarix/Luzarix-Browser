/** Proxies as people write them: a URL, or `host:port[:user:password]`, one or many. Pure functions. */

export type ProxyProtocol = "http" | "https" | "socks4" | "socks5";

/** The types a proxy can have, in the order every choice shows them. */
export const PROTOCOLS: ProxyProtocol[] = ["http", "https", "socks4", "socks5"];

/** The form the service accepts (`ProxyUrl` of `lba/1`). */
const URL_FORM = /^(http|https|socks4|socks4a|socks5):\/\/([^@/\s]+@)?([^@/\s:[\]]+|\[[0-9A-Fa-f:.]+\]):[0-9]{1,5}$/;

/** `host:port` with what follows it: `:user:password`. An IPv6 address stands in brackets. */
const ADDRESS = /^([^@/\s:[\]]+|\[[0-9A-Fa-f:.]+\]):([0-9]{1,5})(?::([^:]*):([^:]*))?$/;

/** `user:password:host:port`, as some sellers write it. */
const TURNED = /^([^:]*):([^:]*):([^@/\s:[\]]+|\[[0-9A-Fa-f:.]+\]):([0-9]{1,5})$/;

/** One proxy taken apart, as the form for a single one shows it. */
export interface ProxyParts {
  protocol: ProxyProtocol;
  host: string;
  port: string;
  user: string;
  password: string;
}

export interface ProxyLines {
  /** Lines read as proxy URLs, in order. */
  urls: string[];
  /** 1-based numbers of the lines that are not proxies. */
  rejected: number[];
}

function validPort(port: string): boolean {
  return /^[0-9]{1,5}$/.test(port) && Number(port) >= 1 && Number(port) <= 65535;
}

function unescaped(text: string): string {
  try {
    return decodeURIComponent(text);
  } catch {
    return text;
  }
}

/** The URL of a proxy written into fields, or `null` while they are not a proxy. */
export function partsUrl({ protocol, host, port, user, password }: ProxyParts): string | null {
  // A SOCKS4 proxy knows a user name but no password.
  const secret = password && protocol !== "socks4" ? `:${encodeURIComponent(password)}` : "";
  const auth = user || secret ? `${encodeURIComponent(user)}${secret}@` : "";
  const url = `${protocol}://${auth}${host.trim()}:${port.trim()}`;
  return validPort(port.trim()) && URL_FORM.test(url) ? url : null;
}

function schemeOf(name: string): ProxyProtocol | null {
  const known: Record<string, ProxyProtocol> = { http: "http", https: "https", socks4: "socks4", socks4a: "socks4", socks5: "socks5", socks5h: "socks5" };
  return known[name.toLowerCase()] ?? null;
}

/** Host, port, user and password of an address without its type, in any order people write them. */
function splitAddress(text: string): Omit<ProxyParts, "protocol"> | null {
  const [, host, port, user = "", password = ""] = ADDRESS.exec(text) ?? [];
  if (host && validPort(port)) return { host, port, user, password };
  const [, first, second, turnedHost, turnedPort] = TURNED.exec(text) ?? [];
  if (turnedHost) return { host: turnedHost, port: turnedPort, user: first, password: second };
  const at = text.lastIndexOf("@");
  const [, exit, exitPort, extra] = at < 0 ? [] : (ADDRESS.exec(text.slice(at + 1)) ?? []);
  if (!exit || extra !== undefined) return null;
  const [name, ...secret] = text.slice(0, at).split(":");
  return { host: exit, port: exitPort, user: name, password: secret.join(":") };
}

/** A pasted proxy taken apart, or `null` when it is not one. Without a type it takes `protocol`. */
export function readProxy(line: string, protocol: ProxyProtocol): ProxyParts | null {
  const text = line.trim();
  const mark = text.indexOf("://");
  const scheme = mark < 0 ? protocol : schemeOf(text.slice(0, mark));
  const address = splitAddress(mark < 0 ? text : text.slice(mark + 3).replace(/\/+$/, ""));
  if (!scheme || !address) return null;
  // Only a URL writes its special characters as `%XX`.
  const parts = mark < 0 ? address : { ...address, user: unescaped(address.user), password: unescaped(address.password) };
  const read = { protocol: scheme, ...parts };
  return partsUrl(read) ? read : null;
}

/** One line as a proxy URL, or `null`. Lines without a type take `protocol`. */
export function proxyUrl(line: string, protocol: ProxyProtocol): string | null {
  const text = line.trim();
  const mark = text.indexOf("://");
  if (mark >= 0 && URL_FORM.test(text) && validPort(text.slice(text.lastIndexOf(":") + 1))) return text;
  const parts = readProxy(text, protocol);
  return parts && partsUrl(parts);
}

/** Every non-empty line, read with `proxyUrl`; a line starting with `#` is a note. */
export function readProxyLines(text: string, protocol: ProxyProtocol): ProxyLines {
  const urls: string[] = [];
  const rejected: number[] = [];
  text.split(/\r?\n/).forEach((line, index) => {
    if (line.trim() === "" || line.trim().startsWith("#")) return;
    const url = proxyUrl(line, protocol);
    if (url) urls.push(url);
    else rejected.push(index + 1);
  });
  return { urls, rejected };
}

/** The text with every readable line as a URL, the others as written: the service names those by their numbers. */
export function plainLines(text: string, protocol: ProxyProtocol): string {
  return text.split(/\r?\n/).map((line) => (line.trim().startsWith("#") ? line : (proxyUrl(line, protocol) ?? line))).join("\n");
}
