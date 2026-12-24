/** `service.settings`: the service's settings, read and replaced whole; `service.remote_access`. */

import { call } from "./invoke";
import type { RemoteAccessStatus, ServiceSettings } from "./types";

export const settingsApi = {
  get: () => call<ServiceSettings>("settings_get"),
  set: (settings: ServiceSettings) => call<ServiceSettings>("settings_set", { settings }),
};

/** `service.remote_access`: the API over the network. */
export const remoteAccessApi = {
  status: () => call<RemoteAccessStatus>("remote_access_status"),
  token: () => call<{ token: string }>("remote_access_token"),
  replaceToken: () => call<{ token: string }>("remote_access_replace_token"),
};
