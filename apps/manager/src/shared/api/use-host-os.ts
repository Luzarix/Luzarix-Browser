import * as React from "react";
import { serviceApi } from "./service";
import type { OsName } from "./types";

let hostOs: Promise<OsName | null> | null = null;

/** The operating system of the computer the service runs on (asked once; null until known or when unknown). */
export function useHostOs(): OsName | null {
  const [os, setOs] = React.useState<OsName | null>(null);
  React.useEffect(() => {
    let live = true;
    hostOs ??= serviceApi.info().then((view) => view.status.os, () => {
      hostOs = null;
      return null;
    });
    void hostOs.then((value) => {
      if (live) setOs(value);
    });
    return () => {
      live = false;
    };
  }, []);
  return os;
}
