import * as React from "react";
import { extensionsApi, type ExtensionInfo } from "@/shared/api/extensions";
import { asCommandError } from "@/shared/api/invoke";
import type { CommandError } from "@/shared/api/types";
import { useBulk } from "../use-bulk";
import { useExtensionChanges } from "./use-changes";

export interface Extensions {
  /** Null until read. */
  list: ExtensionInfo[] | null;
  error: CommandError | null;
  /** The extension a change is running for. */
  busy: string | null;
  reload: () => void;
  change: (extension: string, switches: { enabled?: boolean; pinned?: boolean }) => Promise<boolean>;
  remove: (extension: string) => Promise<boolean>;
}

/** The extensions of profile `id`, followed as they change here, in another program or in the profile's window;
 * `onChanged` is awaited before a change made here counts as done. */
export function useExtensions(id: string, onChanged: () => Promise<void>): Extensions {
  const bulk = useBulk();
  const [list, setList] = React.useState<ExtensionInfo[] | null>(null);
  const [error, setError] = React.useState<CommandError | null>(null);
  const [busy, setBusy] = React.useState<string | null>(null);
  const reads = React.useRef(0);
  const reload = React.useCallback(() => {
    const read = ++reads.current;
    const newest = (action: () => void) => read === reads.current && action();
    extensionsApi.list(id).then(
      (found) => newest(() => {
        setList(found);
        setError(null);
      }),
      (thrown) => newest(() => setError(asCommandError(thrown))),
    );
  }, [id]);
  React.useEffect(reload, [reload]);
  useExtensionChanges(id, reload);
  const run = async (extension: string, call: Parameters<typeof bulk>[2]) => {
    setBusy(extension);
    try {
      const done = await bulk("extension", [id], call, "force_required");
      await onChanged();
      return done.length > 0;
    } finally {
      setBusy(null);
      reload();
    }
  };
  return {
    list,
    error,
    busy,
    reload,
    change: (extension, switches) => run(extension, (ids, force) => extensionsApi.update(ids, extension, switches, force)),
    remove: (extension) => run(extension, (ids, force) => extensionsApi.remove(ids, extension, force)),
  };
}
