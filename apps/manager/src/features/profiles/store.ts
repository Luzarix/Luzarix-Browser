/** The profile list as the window keeps it: rows by id, kept current by `profile.*` events. Pure functions. */

import type { Notice, ProfileRow, ProfileSummary, RunStatus } from "@/shared/api/types";

export type ProfileMap = ReadonlyMap<string, ProfileRow>;

export function fromList(list: ProfileSummary[]): ProfileMap {
  return new Map(list.map((profile) => [profile.id, profile]));
}

/** What a batch of events changed. */
export interface Applied {
  profiles: ProfileMap;
  /** A proxy was added, changed or checked: the chips need the proxy list again. */
  proxiesChanged: boolean;
}

/** Applies a batch of events; the map is copied once per batch, and only when a profile event is in it. */
export function applyNotices(profiles: ProfileMap, notices: Notice[]): Applied {
  let next: Map<string, ProfileRow> | null = null;
  let proxiesChanged = false;
  const edit = () => (next ??= new Map(profiles));
  for (const { method, params } of notices) {
    if (method.startsWith("proxy.")) proxiesChanged = true;
    if (method === "profile.added" || method === "profile.updated") {
      const profile = params.profile as ProfileSummary;
      const old = (next ?? profiles).get(profile.id);
      edit().set(profile.id, { ...profile, error: old?.error });
    } else if (method === "profile.removed") {
      edit().delete(params.id as string);
    } else if (method === "profile.state") {
      const id = params.id as string;
      const old = (next ?? profiles).get(id);
      if (!old) continue;
      const status = params.status as RunStatus;
      const error = (params.error as string | undefined) ?? (status === "starting" ? undefined : old.error);
      const started = status === "running" ? new Date().toISOString() : old.last_started_at;
      const waiting_for = params.waiting_for as ProfileRow["waiting_for"];
      edit().set(id, { ...old, status, waiting_for, error, last_started_at: started });
    }
  }
  return { profiles: next ?? profiles, proxiesChanged };
}

/** Whether a profile event names a proxy that is not in `known` (it came with an imported profile). */
export function namesUnknownProxy(notices: Notice[], known: ReadonlyMap<string, unknown>): boolean {
  return notices.some(({ params }) => {
    const proxy = (params.profile as ProfileSummary | undefined)?.proxy;
    return proxy !== undefined && !known.has(proxy);
  });
}

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

/** Rows ordered by name (numbers in names in their numeric order: `Shop 2` before `Shop 10`). */
export function sortedRows(profiles: ProfileMap): ProfileRow[] {
  return [...profiles.values()].sort((a, b) => collator.compare(a.name, b.name) || a.id.localeCompare(b.id));
}

/** A profile that runs or is on its way up or down. */
export function isActive(status: RunStatus): boolean {
  return status === "starting" || status === "running" || status === "stopping";
}
