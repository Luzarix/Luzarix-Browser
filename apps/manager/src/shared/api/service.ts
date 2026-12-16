/** `service` group. */

import { call } from "./invoke";
import type { ServiceView } from "./types";

export const serviceApi = {
  /** `service.info` and the session; connecting starts `lbd` when none runs. */
  info: () => call<ServiceView>("service_info"),
};
