/** Where extensions come from: what can be added among the paths dropped onto the window, and the ones chosen for a
 * profile that is still being made. Pure. */

import type { ExtensionSource, PackageInfo } from "@/shared/api/extensions";

/** Files that belong to other parts of the window. */
const OTHERS = /\.(lbprofile|json|txt)$/i;

/** The extensions among dropped paths: folders, `.crx` and `.zip` files (whether a folder is one, the service says). */
export function extensionPaths(paths: string[]): string[] {
  return paths.filter((path) => !OTHERS.test(path));
}

/** An extension waiting for its profile. */
export interface Chosen {
  key: string;
  source: ExtensionSource;
  name: string;
  /** Its version, or the place it is taken from. */
  note: string;
  icon?: string;
}

/** `chosen` with `sources` after it, each once. */
export function withSources(chosen: readonly Chosen[], sources: readonly ExtensionSource[], library: readonly PackageInfo[]): Chosen[] {
  const next = [...chosen];
  for (const source of sources) {
    const key = "path" in source ? source.path : source.package;
    if (next.some((each) => each.key === key)) continue;
    const known = "package" in source ? library.find((entry) => entry.package === source.package) : undefined;
    const name = known?.name ?? key.split(/[\\/]/).filter(Boolean).at(-1) ?? key;
    next.push({ key, source, name, note: known?.version ?? key, icon: known?.icon });
  }
  return next;
}
