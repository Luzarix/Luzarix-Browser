/** `profiles` group: the whole list and bulk actions with an outcome per profile. `operation` names an action the
 * window follows (`bulk-progress` events, `operationsApi.cancel`). */

import { call } from "./invoke";
import type { Draft, Outcome, ProfileSummary } from "./types";

type Operation = string | undefined;

export const profilesApi = {
  all: () => call<ProfileSummary[]>("profiles_all"),
  create: (draft: Draft, operation?: Operation) => call<Outcome[]>("profiles_create", { draft, operation }),
  /** Profiles started from the manager open a window on the desktop (manual work, plan §7.1) until the live view
   * shows offscreen ones; API clients keep the profile's own mode. */
  start: (ids: string[], confirmErrors = false, operation?: Operation) =>
    call<Outcome[]>("profiles_start", { ids, confirm_errors: confirmErrors, window_mode: "visible", operation }),
  stop: (ids: string[], force = false, operation?: Operation) => call<Outcome[]>("profiles_stop", { ids, force, operation }),
  remove: (ids: string[], force = false, operation?: Operation) =>
    call<Outcome[]>("profiles_delete", { ids, force, operation }),
  move: (ids: string[], folder: string | null, force = false, operation?: Operation) =>
    call<Outcome[]>("profiles_move", { ids, folder, force, operation }),
  clone: (id: string, name: string) => call<void>("profiles_clone", { id, name }),
};
