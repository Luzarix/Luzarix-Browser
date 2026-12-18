/** `service.settings`: the service's settings, read and replaced whole. */

import { call } from "./invoke";
import type { ServiceSettings } from "./types";

export const settingsApi = {
  get: () => call<ServiceSettings>("settings_get"),
  set: (settings: ServiceSettings) => call<ServiceSettings>("settings_set", { settings }),
};
