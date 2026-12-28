import * as React from "react";
import { enginesApi } from "@/shared/api/engines";
import { serviceEvents, subscribe } from "@/shared/api/events";
import { asCommandError } from "@/shared/api/invoke";
import { useErrorToast } from "@/shared/ui/use-error-toast";
import { followed, NO_ENGINE_VIEW, type EngineView } from "./engine-view";
import { useReconnect } from "./use-reconnect";

interface EngineInstall extends EngineView {
  /** Installs the newest engine; how it goes is seen in the view. */
  install: () => void;
  cancel: () => void;
}

/** Errors of an installation that never began: no event tells them. */
const UNTOLD = ["unreachable", "not_supported"];

const EngineContext = React.createContext<EngineInstall>({ ...NO_ENGINE_VIEW, install: () => undefined, cancel: () => undefined });

/** Follows the installation of the engine for the whole window. */
export function EngineInstallProvider({ children }: { children: React.ReactNode }) {
  const fail = useErrorToast();
  const [view, setView] = React.useState<EngineView>(NO_ENGINE_VIEW);
  const load = React.useCallback(async () => {
    // A service of an earlier version does not tell: nothing is shown then.
    const state = await enginesApi.installState().catch(() => null);
    setView((current) => ({ ...current, state }));
  }, []);
  React.useEffect(() => {
    // The state is set when the service answers, never synchronously here.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    void load();
    return subscribe(() => serviceEvents.batch((notices) => setView((current) => followed(current, notices, Date.now()))));
  }, [load]);
  useReconnect(load);
  const install = React.useCallback(() => {
    setView((current) => ({ ...current, wanted: true }));
    enginesApi.install().catch((thrown) => {
      if (UNTOLD.includes(asCommandError(thrown).kind)) fail(thrown);
    });
  }, [fail]);
  const cancel = React.useCallback(() => void enginesApi.cancelInstall().catch(() => false), []);
  const value = React.useMemo(() => ({ ...view, install, cancel }), [view, install, cancel]);
  return <EngineContext.Provider value={value}>{children}</EngineContext.Provider>;
}

export function useEngineInstall(): EngineInstall {
  return React.useContext(EngineContext);
}
