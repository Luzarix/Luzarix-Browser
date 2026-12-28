import * as React from "react";
import { subscribe } from "@/shared/api/events";
import { programApi, type ProgramView, type UpdateMode } from "@/shared/api/program";

/** The program's version, choice of updates and the update under way. */
export function useProgram() {
  const [view, setView] = React.useState<ProgramView | null>(null);
  React.useEffect(() => {
    let live = true;
    programApi.info().then((read) => {
      if (live) setView(read);
    }, () => undefined);
    const stop = subscribe(() => programApi.stage((update) => setView((current) => current && { ...current, update })));
    return () => {
      live = false;
      stop();
    };
  }, []);
  const setMode = (updates: UpdateMode) => {
    setView((current) => current && { ...current, preferences: { updates } });
    void programApi.setMode(updates);
  };
  return { view, setMode };
}
