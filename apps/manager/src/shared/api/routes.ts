/** How profiles reach the internet: directly, through a proxy of the list or through the Tor network. */

import { call } from "./invoke";
import type { Outcome, Route } from "./types";

type Operation = string | undefined;

export const routesApi = {
  /** Gives the profiles a way to the internet; their other network settings stay. */
  assign: (ids: string[], route: Route, force = false, operation?: Operation) =>
    call<Outcome[]>("profiles_assign_route", { ids, route, force, operation }),
  /** Another address in the same country for running profiles that go through Tor; what is open ends. */
  changeExit: (ids: string[], force = false, operation?: Operation) =>
    call<Outcome[]>("profiles_change_exit", { ids, force, operation }),
};
