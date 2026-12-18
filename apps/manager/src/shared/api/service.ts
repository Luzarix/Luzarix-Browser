/** `service` group. */

import { call } from "./invoke";
import type { ServiceView } from "./types";

export const serviceApi = {
  /** `service.info` and the session; connecting starts `lbd` when none runs. */
  info: () => call<ServiceView>("service_info"),
  /** This computer's recipient code: others encrypt profile transfer files to it. */
  identity: () => call<{ recipient_code: string; key_fingerprint: string }>("transfer_identity"),
};
