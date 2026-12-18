import * as React from "react";
import { dataApi, type CookieFormat } from "@/shared/api/data";
import { asCommandError } from "@/shared/api/invoke";
import type { CommandError } from "@/shared/api/types";
import { exportName, formatOf, kindsOf, type ClearGroup } from "./cookie-text";

export type DataBusy = "importing" | "exporting" | "clearing" | null;

export interface DataActions {
  /** Cookies of the running profile (null until read). */
  count: number | null;
  busy: DataBusy;
  error: CommandError | null;
  /** Stores the cookies of `text`; resolves to how many were stored (null: failed). */
  importText: (text: string) => Promise<number | null>;
  /** Writes the cookies to the Downloads folder; resolves to the file's path (null: failed). */
  exportTo: (format: CookieFormat) => Promise<string | null>;
  clear: (groups: ClearGroup[]) => Promise<boolean>;
}

/** The Data tab's calls for the running profile `id` named `name`. */
export function useData(id: string, name: string): DataActions {
  const [count, setCount] = React.useState<number | null>(null);
  const [busy, setBusy] = React.useState<DataBusy>(null);
  const [error, setError] = React.useState<CommandError | null>(null);
  const recount = React.useCallback(() => {
    dataApi.cookieCount(id).then(setCount, (thrown) => setError(asCommandError(thrown)));
  }, [id]);
  React.useEffect(recount, [recount]);
  const run = async <T,>(what: DataBusy, action: () => Promise<T>): Promise<T | null> => {
    setBusy(what);
    setError(null);
    try {
      return await action();
    } catch (thrown) {
      setError(asCommandError(thrown));
      return null;
    } finally {
      setBusy(null);
      recount();
    }
  };
  return {
    count,
    busy,
    error,
    importText: (text) => run("importing", () => dataApi.importCookies(id, formatOf(text), text)),
    exportTo: (format) => run("exporting", () => dataApi.exportCookies(id, format, exportName(name, format, new Date()))),
    clear: async (groups) => (await run("clearing", () => dataApi.clear(id, kindsOf(groups)))) !== null,
  };
}
