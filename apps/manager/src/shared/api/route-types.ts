/** How a profile reaches the internet (`network` of `lbp/1`). */

/** Tor's settings of a profile: the country it leaves in (absent: any). */
export interface TorRoute {
  country?: string;
}

/** The way of a profile to the internet: a proxy of the list, or Tor; direct with neither. */
export interface Route {
  proxy?: string;
  tor?: TorRoute;
}
