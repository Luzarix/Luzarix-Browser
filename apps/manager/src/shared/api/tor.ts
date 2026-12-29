/** `tor` group: the program's connection to the Tor network, and the countries it can be left in. */

import { call } from "./invoke";

export type TorStage = "off" | "connecting" | "ready" | "failed";

export type TorProblem = "offline" | "blocked" | "clock" | "other";

/** `tor.status`, and the payload of `tor.state`. */
export interface TorState {
  stage: TorStage;
  /** How much of the way to `ready` is done, 0 to 100. */
  percent: number;
  /** What holds it up while `connecting`, or why it was given up (`failed`). */
  problem?: TorProblem;
  detail?: string;
}

export interface TorCountry {
  /** Two-letter code. */
  country: string;
  exits: number;
}

/** `tor.countries`: those with the most exits first. */
export interface TorCountryList {
  as_of: string;
  countries: TorCountry[];
}

export const torApi = {
  status: () => call<TorState>("tor_status"),
  countries: () => call<TorCountryList>("tor_countries"),
};
