import * as React from "react";
import { dataApi } from "@/shared/api/data";
import { editorApi } from "@/shared/api/editor";
import { asCommandError } from "@/shared/api/invoke";
import { proxiesApi } from "@/shared/api/proxies";
import { storedCheckService } from "@/shared/lib/check-service";
import type { CommandError, LeakReport, ProfileInfo, ProxyInfo, ValidationReport } from "@/shared/api/types";

export interface CheckState {
  info: ProfileInfo | null;
  /** The profile's proxy (null: none, or not in the list). */
  proxy: ProxyInfo | null;
  report: ValidationReport | null;
  running: boolean;
  checking: boolean;
  /** The leak check of this visit (null: not run). */
  leaks: LeakReport | null;
  leaking: boolean;
  error: CommandError | null;
  /** Checks the profile's proxy again; the validator then compares with its new exit. */
  recheck: () => Promise<void>;
  /** Looks for leaks of the running profile (about ten seconds). */
  checkLeaks: () => Promise<void>;
  /** Opens a page in the running profile. */
  open: (url: string) => Promise<void>;
}

interface Loaded {
  id: string;
  info: ProfileInfo;
  proxy: ProxyInfo | null;
  report: ValidationReport | null;
}

/** The profile, its proxy and the validator's report (locale rules against the proxy's latest exit country). */
async function load(id: string): Promise<Loaded> {
  const [info, proxies] = await Promise.all([editorApi.get(id), proxiesApi.all()]);
  const proxy = proxies.find((each) => each.id === info.profile.network.proxy) ?? null;
  const exit = proxy?.last_check?.exit?.country ?? info.state.resolved?.exit?.country;
  const { device, locale, network } = info.profile;
  const report = await editorApi.validate(device, locale, network, exit).catch(() => null);
  return { id, info, proxy, report };
}

/** The leak check of the visit to profile `id`; what goes wrong is told to `onError` (null: a new try). */
function useLeakCheck(id: string | null, onError: (error: CommandError | null) => void) {
  const [found, setFound] = React.useState<{ id: string; report: LeakReport } | null>(null);
  const [leaking, setLeaking] = React.useState(false);
  const checkLeaks = async () => {
    if (!id) return;
    setLeaking(true);
    setFound(null);
    onError(null);
    try {
      setFound({ id, report: await dataApi.checkLeaks(id) });
    } catch (thrown) {
      onError(asCommandError(thrown));
    } finally {
      setLeaking(false);
    }
  };
  return { leaks: found?.id === id ? found.report : null, leaking, checkLeaks };
}

/** What the Check screen shows of profile `id` (null: closed), and its actions. */
export function useCheck(id: string | null): CheckState {
  const [loaded, setLoaded] = React.useState<Loaded | null>(null);
  const [checking, setChecking] = React.useState(false);
  const [error, setError] = React.useState<CommandError | null>(null);
  const leakCheck = useLeakCheck(id, setError);
  const reload = React.useCallback((target: string) => load(target).then(setLoaded, (thrown) => setError(asCommandError(thrown))), []);
  React.useEffect(() => {
    if (id) void reload(id);
  }, [id, reload]);
  const current = loaded && loaded.id === id ? loaded : null;
  const recheck = async () => {
    if (!id || !current?.proxy) return;
    setChecking(true);
    try {
      await proxiesApi.check([current.proxy.id], storedCheckService());
      await reload(id);
    } finally {
      setChecking(false);
    }
  };
  const open = async (url: string) => {
    if (id) await dataApi.openPage(id, url).catch((thrown) => setError(asCommandError(thrown)));
  };
  const status = current?.info.status;
  const running = status !== undefined && status !== "stopped" && status !== "crashed";
  return {
    info: current?.info ?? null,
    proxy: current?.proxy ?? null,
    report: current?.report ?? null,
    running,
    checking,
    ...leakCheck,
    error,
    recheck,
    open,
  };
}
