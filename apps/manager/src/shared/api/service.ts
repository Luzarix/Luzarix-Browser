/** `service` group. */

import type { EngineInfo } from "./engine-types";
import { call } from "./invoke";
import type { ServiceView } from "./types";

export const serviceApi = {
  /** `service.info` and the session; connecting starts `lbd` when none runs. */
  info: () => call<ServiceView>("service_info"),
  /** The installed engines, newest first, and how far each has come. */
  engines: () => call<{ engines: EngineInfo[] }>("engines_list").then((list) => list.engines),
  /** The manager's version, licence and NOTICE (built into the program). */
  about: () => call<{ version: string; license: string; notice: string }>("about_info"),
  /** This computer's recipient code: others encrypt profile transfer files to it. */
  identity: () => call<{ recipient_code: string; key_fingerprint: string }>("transfer_identity"),
};
