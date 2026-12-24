/** What the window sends to make profiles (`profiles_create`). */

import type { DeviceModel, FingerprintRequest, Profile, ProfileColor } from "./types";

/** New profiles: one per name; each gets its own seed. */
export interface Draft {
  names: string[];
  folder?: string;
  tags?: string[];
  fingerprint?: FingerprintRequest;
  /** A model the user looked at, used as it is (one profile). */
  device?: DeviceModel;
  /** Field paths of that model the user fixed. */
  locks?: string[];
  /** Proxy URLs, given to the profiles in turn. */
  proxies?: string[];
  color?: ProfileColor;
  notes?: string;
  /** Settings of every new profile; absent ones are the service's own. */
  locale?: Profile["locale"];
  network?: Profile["network"];
  start?: Profile["start"];
  behavior?: Profile["behavior"];
  automation?: Profile["automation"];
}
