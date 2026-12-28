import * as React from "react";
import { serviceEvents, subscribe } from "@/shared/api/events";
import { enginesApi } from "@/shared/api/engines";
import type { EngineInfo } from "@/shared/api/engine-types";
import type { Notice } from "@/shared/api/types";

/** The shares grow from day to day: a window that stays open shows them from now and then. */
const REFRESH_MS = 60_000;

/** The installed engines, newest first, read again at every `round`, when one arrives or is withdrawn, and every minute. */
export function useEngines(round: number): EngineInfo[] {
  const [engines, setEngines] = React.useState<EngineInfo[]>([]);
  React.useEffect(() => {
    let live = true;
    const read = () => {
      enginesApi.list().then((now) => live && setEngines(now), () => undefined);
    };
    read();
    const timer = setInterval(read, REFRESH_MS);
    const stop = subscribe(() =>
      serviceEvents.batch((notices) => {
        const changed = ({ method, params }: Notice) => method === "engine.withdrawn" || (method === "engine.install_state" && params.stage === "installed");
        if (notices.some(changed)) read();
      }),
    );
    return () => {
      live = false;
      clearInterval(timer);
      stop();
    };
  }, [round]);
  return engines;
}
