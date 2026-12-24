import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { extensionsApi, type ExtensionSource, type PackageInfo } from "@/shared/api/extensions";
import { useToast } from "@/shared/ui/toaster";
import { useBulk, type BulkCall } from "../use-bulk";

export interface Adding {
  library: PackageInfo[];
  busy: boolean;
  /** Adds each extension to every profile; how many profiles have all of them now. */
  add: (sources: ExtensionSource[]) => Promise<number>;
}

/** The packages added before, and reading them again. */
export function useLibrary(): { library: PackageInfo[]; readLibrary: () => Promise<void> } {
  const [library, setLibrary] = React.useState<PackageInfo[]>([]);
  const readLibrary = React.useCallback(() => extensionsApi.library().then(setLibrary, () => undefined), []);
  React.useEffect(() => {
    void readLibrary();
  }, [readLibrary]);
  return { library, readLibrary };
}

/** Adds each extension to every profile (`ids`, or their names), with a message for each one added; how many profiles
 * have all of them now. */
export function useInstall(): (ids: string[], sources: ExtensionSource[]) => Promise<number> {
  const { t, tp } = useI18n();
  const toast = useToast();
  const bulk = useBulk();
  return React.useCallback(async (ids, sources) => {
    let everywhere = ids.length;
    for (const source of sources) {
      let name = "";
      const install: BulkCall = async (list, force, operation) => {
        const added = await extensionsApi.install(list, source, force, operation);
        name = added.name ?? name;
        return added.outcomes;
      };
      const done = await bulk("extension", ids, install, "force_required");
      everywhere = Math.min(everywhere, done.length);
      if (done.length > 0) toast(ids.length === 1 ? t("extensions.added", { name }) : tp("extensions.added_to", done.length, { name }));
    }
    return everywhere;
  }, [bulk, t, toast, tp]);
}

/** Adding extensions to the profiles `ids`. */
export function useAdd(ids: string[]): Adding {
  const install = useInstall();
  const { library, readLibrary } = useLibrary();
  const [busy, setBusy] = React.useState(false);
  const add = async (sources: ExtensionSource[]) => {
    setBusy(true);
    try {
      return await install(ids, sources);
    } finally {
      setBusy(false);
      void readLibrary();
    }
  };
  return { library, busy, add };
}
