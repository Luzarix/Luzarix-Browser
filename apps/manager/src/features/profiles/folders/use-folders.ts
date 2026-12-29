import * as React from "react";
import { serviceEvents, subscribe } from "@/shared/api/events";
import { foldersApi, type FolderInfo } from "@/shared/api/folders";
import type { ProfileRow } from "@/shared/api/types";
import { coalesced } from "@/shared/lib/coalesced";
import { useReconnect } from "@/shared/lib/use-reconnect";
import { folderList, type FolderList } from "./list";

export interface Folders extends FolderList {
  reload: () => Promise<void>;
}

/** The folders the service keeps, read again whenever one changes, with the profiles in them now. */
export function useFolders(rows: ProfileRow[]): Folders {
  const [kept, setKept] = React.useState<FolderInfo[] | null>(null);
  const load = React.useCallback(async () => {
    try {
      setKept(await foldersApi.list());
    } catch {
      // What was read before stays; without anything the folders are those the profiles name.
    }
  }, []);
  React.useEffect(() => {
    // The state is set when the service answers, never synchronously here.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    void load();
    const follow = coalesced(load);
    return subscribe(() =>
      serviceEvents.batch((notices) => {
        if (notices.some((notice) => notice.method === "folders.changed")) follow();
      }),
    );
  }, [load]);
  useReconnect(load);
  const list = React.useMemo(() => folderList(kept, rows), [kept, rows]);
  return React.useMemo(() => ({ ...list, reload: load }), [list, load]);
}
