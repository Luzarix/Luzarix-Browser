import * as React from "react";
import { serviceEvents, subscribe } from "@/shared/api/events";
import { asCommandError } from "@/shared/api/invoke";
import { serviceApi } from "@/shared/api/service";
import type { CommandError, ServiceView } from "@/shared/api/types";

export type LinkState = "connecting" | "connected" | "offline";

export interface ServiceState {
  view: ServiceView | null;
  error: CommandError | null;
  link: LinkState;
  reload: () => Promise<void>;
}

const ServiceContext = React.createContext<ServiceState | null>(null);

/** Counts of the service change with every profile event: they are read again a moment after the last one. */
const REFRESH_AFTER_EVENTS_MS = 800;

function useServiceState(): ServiceState {
  const [view, setView] = React.useState<ServiceView | null>(null);
  const [error, setError] = React.useState<CommandError | null>(null);
  const [link, setLink] = React.useState<LinkState>("connecting");
  const load = React.useCallback(async () => {
    try {
      const info = await serviceApi.info();
      setView(info);
      setError(null);
      setLink("connected");
    } catch (thrown) {
      setError(asCommandError(thrown));
      setLink("offline");
    }
  }, []);
  React.useEffect(() => {
    // The state is set when the service answers, never synchronously here.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    void load();
  }, [load]);
  React.useEffect(
    () =>
      subscribe(() =>
        serviceEvents.link((state) => {
          if (state.connected) void load();
          else setLink("offline");
        }),
      ),
    [load],
  );
  React.useEffect(() => {
    let timer = 0;
    const stop = subscribe(() =>
      serviceEvents.batch(() => {
        window.clearTimeout(timer);
        timer = window.setTimeout(() => void load(), REFRESH_AFTER_EVENTS_MS);
      }),
    );
    return () => {
      window.clearTimeout(timer);
      stop();
    };
  }, [load]);
  return { view, error, link, reload: load };
}

/** The service as the whole window sees it: its info and whether the manager is connected. */
export function ServiceProvider({ children }: { children: React.ReactNode }) {
  const state = useServiceState();
  return <ServiceContext.Provider value={state}>{children}</ServiceContext.Provider>;
}

export function useService(): ServiceState {
  const state = React.useContext(ServiceContext);
  if (!state) throw new Error("useService outside ServiceProvider");
  return state;
}
