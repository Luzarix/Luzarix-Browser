/** `proxies` group, and assigning a proxy to profiles. */

import { call } from "./invoke";
import type { Outcome, ProxyImportResult, ProxyInfo, ProxyProtocol } from "./types";

type Operation = string | undefined;

export const proxiesApi = {
  all: () => call<ProxyInfo[]>("proxies_all"),
  /** One proxy per line (`protocol://[user:pass@]host:port` or `host:port[:user:pass]`). */
  import: (text: string, defaultProtocol?: ProxyProtocol) =>
    call<ProxyImportResult>("proxies_import", { params: { text, default_protocol: defaultProtocol, tags: [] } }),
  /** A failed check is a result (`last_check.ok` false), not an error. */
  check: (ids: string[], operation?: Operation) => call<Outcome[]>("proxies_check", { ids, operation }),
  rotate: (id: string) => call<unknown>("proxies_rotate", { id }),
  remove: (ids: string[], detach = false) => call<Outcome[]>("proxies_delete", { ids, detach }),
  /** Gives the profiles `proxy` (null: none). */
  assign: (ids: string[], proxy: string | null, force = false, operation?: Operation) =>
    call<Outcome[]>("profiles_assign_proxy", { ids, proxy, force, operation }),
};
