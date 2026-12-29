import * as React from "react";
import { serviceEvents, subscribe } from "@/shared/api/events";
import { torApi, type TorState } from "@/shared/api/tor";
import type { Notice } from "@/shared/api/types";
import { useReconnect } from "./use-reconnect";

const TorContext = React.createContext<TorState | null>(null);

/** The connection after a batch of events; the same one when none is about it. */
export function torAfter(state: TorState | null, notices: Notice[]): TorState | null {
  const told = notices.filter(({ method }) => method === "tor.state").at(-1);
  return told ? (told.params as unknown as TorState) : state;
}

/** Follows the program's connection to the Tor network for the whole window. */
export function TorProvider({ children }: { children: React.ReactNode }) {
  const [state, setState] = React.useState<TorState | null>(null);
  const load = React.useCallback(async () => {
    // A service of an earlier version does not know Tor: nothing is shown then.
    setState(await torApi.status().catch(() => null));
  }, []);
  React.useEffect(() => {
    // The state is set when the service answers, never synchronously here.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    void load();
    return subscribe(() => serviceEvents.batch((notices) => setState((current) => torAfter(current, notices))));
  }, [load]);
  useReconnect(load);
  return <TorContext.Provider value={state}>{children}</TorContext.Provider>;
}

/** Null: not known yet. */
export function useTor(): TorState | null {
  return React.useContext(TorContext);
}
