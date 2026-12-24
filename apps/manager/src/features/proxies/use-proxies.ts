import * as React from "react";
import { asCommandError } from "@/shared/api/invoke";
import { operationsApi } from "@/shared/api/operations";
import { proxiesApi } from "@/shared/api/proxies";
import type { CommandError, Outcome, Progress, ProxyInfo } from "@/shared/api/types";

export interface Checking {
  operation: string;
  ids: Set<string>;
  progress: Progress | null;
}

export interface ProxiesState {
  proxies: ProxyInfo[];
  loading: boolean;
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
  const [error, setError] = React.useState<CommandError | null>(null);
  const [checking, setChecking] = React.useState<Checking | null>(null);

  const reload = React.useCallback(async () => {
    try {
      setProxies(await proxiesApi.all());
      setError(null);
    } catch (thrown) {
      setError(asCommandError(thrown));
    } finally {
      setLoading(false);
    }
  }, []);

  React.useEffect(() => {
    let live = true;
    proxiesApi.all().then(
      (list) => {
        if (!live) return;
        setProxies(list);
        setLoading(false);
      },
      (thrown) => {
        if (!live) return;
        setError(asCommandError(thrown));
        setLoading(false);
      },
    );
    return () => {
      live = false;
    };
  }, []);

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
  return { proxies, loading, error, checking, reload, check, cancelCheck };
}
