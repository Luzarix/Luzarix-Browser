import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { extensionsApi, type ExtensionSource, type PackageInfo } from "@/shared/api/extensions";
import { useToast } from "@/shared/ui/toaster";
import { useBulk } from "../use-bulk";
import { fileName } from "./sources";

export interface Adding {
  library: PackageInfo[];
  busy: boolean;
  /** Adds each extension to every profile; how many profiles have all of them now. */
  add: (sources: ExtensionSource[]) => Promise<number>;
}

/** Adding extensions to the profiles `ids`, with a message for each extension added. */
export function useAdd(ids: string[]): Adding {
  const { t, tp } = useI18n();
  const toast = useToast();
  const bulk = useBulk();
  const [library, setLibrary] = React.useState<PackageInfo[]>([]);
  const [busy, setBusy] = React.useState(false);
  const readLibrary = React.useCallback(() => extensionsApi.library().then(setLibrary, () => undefined), []);
  React.useEffect(() => {
    void readLibrary();
  }, [readLibrary]);
  const nameOf = (source: ExtensionSource) =>
    "path" in source ? fileName(source.path) : (library.find((entry) => entry.package === source.package)?.name ?? source.package);
  const add = async (sources: ExtensionSource[]) => {
    setBusy(true);
    try {
      let everywhere = ids.length;
      for (const source of sources) {
        const done = await bulk("extension", ids, (list, force, operation) => extensionsApi.install(list, source, force, operation), "force_required");
        everywhere = Math.min(everywhere, done.length);
        if (done.length > 0) toast(ids.length === 1 ? t("extensions.added", { name: nameOf(source) }) : tp("extensions.added_to", done.length, { name: nameOf(source) }));
      }
      return everywhere;
    } finally {
      setBusy(false);
      void readLibrary();
    }
  };
  return { library, busy, add };
}
