import * as React from "react";
import { serviceEvents, subscribe } from "@/shared/api/events";
import { asCommandError } from "@/shared/api/invoke";
import { operationsApi } from "@/shared/api/operations";
import { proxiesApi } from "@/shared/api/proxies";
import type { CommandError, Outcome, Progress, ProxyInfo } from "@/shared/api/types";
import { coalesced } from "@/shared/lib/coalesced";
import { useReconnect } from "@/shared/lib/use-reconnect";

export interface Checking {
  operation: string;
  ids: Set<string>;
  progress: Progress | null;
}

export interface ProxiesState {
  proxies: ProxyInfo[];
  loading: boolean;
  /** The list was read at least once: until then nobody knows how many proxies there are. */
  read: boolean;
  error: CommandError | null;
  checking: Checking | null;
  reload: () => Promise<void>;
  /** Checks the proxies, following the progress; resolves with each one's outcome. */
  check: (ids: string[]) => Promise<Outcome[]>;
  cancelCheck: () => void;
}

/** Follows the progress of the running check (`bulk-progress` of its operation). */
function useCheckProgress(setChecking: React.Dispatch<React.SetStateAction<Checking | null>>) {
  React.useEffect(() => {
    const stop = operationsApi.progress((progress) =>
      setChecking((current) => (current && current.operation === progress.operation ? { ...current, progress } : current)),
    );
    return () => void stop.then((unlisten) => unlisten());
  }, [setChecking]);
}

/** The proxy list and its checks through `service` (several at once, progress from `bulk-progress`). */
export function useProxies(service: string): ProxiesState {
  const [proxies, setProxies] = React.useState<ProxyInfo[]>([]);
  const [loading, setLoading] = React.useState(true);
  const [read, setRead] = React.useState(false);
  const [error, setError] = React.useState<CommandError | null>(null);
  const [checking, setChecking] = React.useState<Checking | null>(null);

  const reload = React.useCallback(async () => {
    try {
      setProxies(await proxiesApi.all());
      setRead(true);
      setError(null);
    } catch (thrown) {
      setError(asCommandError(thrown));
    } finally {
      setLoading(false);
    }
  }, []);

  React.useEffect(() => {
    // The state is set when the service answers, never synchronously here.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    void reload();
  }, [reload]);
  useReconnect(reload);
  // Another program may change the list as well (`proxy.changed`), and proxies in use begin and cease to answer.
  React.useEffect(() => {
    const follow = coalesced(reload);
    return subscribe(() => serviceEvents.batch((notices) => {
      if (notices.some((notice) => notice.method.startsWith("proxy."))) follow();
    }));
  }, [reload]);
  useCheckProgress(setChecking);

  const check = async (ids: string[]) => {
    const operation = `proxies-${Date.now()}`;
    setChecking({ operation, ids: new Set(ids), progress: null });
    try {
      return await proxiesApi.check(ids, service, operation);
    } finally {
      setChecking(null);
      await reload();
    }
  };
  const cancelCheck = () => {
    if (checking) void operationsApi.cancel(checking.operation);
  };
  return { proxies, loading, read, error, checking, reload, check, cancelCheck };
}
