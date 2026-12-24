/** `proxies` group, and assigning a proxy to profiles. */

import { call } from "./invoke";
import type { Outcome, ProxyCheck, ProxyImportResult, ProxyInfo, ProxyProtocol } from "./types";

type Operation = string | undefined;

/** `proxies.add`: the address as a URL, and what the user calls it. */
export interface ProxyDraft {
  url: string;
  name?: string;
  tags?: string[];
  /** A link that gives the proxy a new exit IP. */
  rotate_url?: string;
}

export const proxiesApi = {
  all: () => call<ProxyInfo[]>("proxies_all"),
  add: (params: ProxyDraft) => call<ProxyInfo>("proxies_add", { params }),
  /** One proxy per line (`protocol://[user:pass@]host:port` or `host:port[:user:pass]`). */
  import: (text: string, defaultProtocol?: ProxyProtocol, tags: string[] = []) =>
    call<ProxyImportResult>("proxies_import", { params: { text, default_protocol: defaultProtocol, tags } }),
  /** A failed check is a result (`last_check.ok` false), not an error. `service`: the URL asked for the exit IP (empty: the settings' ones). */
  check: (ids: string[], service: string, operation?: Operation) => call<Outcome[]>("proxies_check", { ids, service: service || undefined, operation }),
  /** Checks a proxy that is not in the list. */
  checkUrl: (url: string, service: string) => call<ProxyCheck>("proxies_check_url", { url, service: service || undefined }),
  /** Sets the name (empty: shown by its address) and the tags. */
  label: (id: string, name: string, tags: string[]) => call<ProxyInfo>("proxies_label", { id, name, tags }),
  rotate: (id: string) => call<unknown>("proxies_rotate", { id }),
  remove: (ids: string[], detach = false) => call<Outcome[]>("proxies_delete", { ids, detach }),
  /** Gives the profiles `proxy` (null: none). */
  assign: (ids: string[], proxy: string | null, force = false, operation?: Operation) =>
    call<Outcome[]>("profiles_assign_proxy", { ids, proxy, force, operation }),
};
