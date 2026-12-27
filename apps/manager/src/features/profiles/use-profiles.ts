import * as React from "react";
import { serviceEvents, subscribe } from "@/shared/api/events";
import { asCommandError } from "@/shared/api/invoke";
import { profilesApi } from "@/shared/api/profiles";
import { proxiesApi } from "@/shared/api/proxies";
import type { CommandError, Notice, ProfileRow, ProxyInfo } from "@/shared/api/types";
import { coalesced } from "@/shared/lib/coalesced";
import { useLatest } from "@/shared/lib/hooks";
import { useReconnect } from "@/shared/lib/use-reconnect";
import { applyNotices, fromList, namesUnknownProxy, sortedRows, type ProfileMap } from "./store";

export interface ProfilesData {
  /** Every profile, ordered by name. */
  rows: ProfileRow[];
  byId: ProfileMap;
  proxies: ReadonlyMap<string, ProxyInfo>;
  loading: boolean;
  /** The list was read at least once: until then nobody knows how many profiles there are. */
  read: boolean;
  error: CommandError | null;
  reload: () => Promise<void>;
}

function useProxies() {
  const [proxies, setProxies] = React.useState<ReadonlyMap<string, ProxyInfo>>(new Map());
  const load = React.useCallback(async () => {
    try {
      const list = await proxiesApi.all();
      setProxies(new Map(list.map((proxy) => [proxy.id, proxy])));
    } catch {
      // The chips show "unknown proxy" until the next load.
    }
  }, []);
  return { proxies, loadProxies: load };
}

/** The whole profile list, loaded once and kept current by the service's events; loaded again on reconnect. */
export function useProfiles(): ProfilesData {
  const [profiles, setProfiles] = React.useState<ProfileMap>(new Map());
  const [loading, setLoading] = React.useState(true);
  const [read, setRead] = React.useState(false);
  const [error, setError] = React.useState<CommandError | null>(null);
  const { proxies, loadProxies } = useProxies();
  const known = useLatest(proxies);
  // Events that arrive while a load is under way are applied on top of its result.
  const buffered = React.useRef<Notice[] | null>(null);

  const load = React.useCallback(async () => {
    buffered.current = [];
    try {
      const list = await profilesApi.all();
      setProfiles(applyNotices(fromList(list), buffered.current ?? []).profiles);
      setRead(true);
      setError(null);
    } catch (thrown) {
      setError(asCommandError(thrown));
    } finally {
      buffered.current = null;
      setLoading(false);
    }
    void loadProxies();
  }, [loadProxies]);

  React.useEffect(() => {
    void load();
  }, [load]);

  React.useEffect(() => {
    const follow = coalesced(loadProxies);
    return subscribe(() =>
      serviceEvents.batch((notices) => {
        if (buffered.current) {
          buffered.current.push(...notices);
          return;
        }
        setProfiles((current) => applyNotices(current, notices).profiles);
        if (notices.some((notice) => notice.method.startsWith("proxy.")) || namesUnknownProxy(notices, known.current)) follow();
      }),
    );
  }, [loadProxies, known]);

  useReconnect(load);

  const rows = React.useMemo(() => sortedRows(profiles), [profiles]);
  return { rows, byId: profiles, proxies, loading, read, error, reload: load };
}
