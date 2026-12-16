/** `fingerprint` group. */

import { call } from "./invoke";
import type { FingerprintRequest, GeneratedFingerprint } from "./types";

export const fingerprintApi = {
  /** A plausible model for the request with a fresh seed, and the validator's report of it (nothing is saved). */
  generate: (request: FingerprintRequest) => call<GeneratedFingerprint>("fingerprint_generate", { request }),
};
