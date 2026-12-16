/** `proxies` group. */

import { call } from "./invoke";
import type { ProxyInfo } from "./types";

export const proxiesApi = {
  all: () => call<ProxyInfo[]>("proxies_all"),
};
