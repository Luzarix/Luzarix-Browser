/** Extensions of the profiles and the packages added before (`extensions.*`); changes are bulk calls. */

import { call } from "./invoke";
import type { Outcome } from "./types";

/** An installed extension of a profile. */
export interface ExtensionInfo {
  id: string;
  name: string;
  version: string;
  enabled: boolean;
  /** Its button is on the toolbar, not only in the extensions menu. */
  pinned: boolean;
  /** Every Google Chrome has it, and sites can ask for it: a profile without it stands out. */
  in_every_chrome: boolean;
  /** A `data:` URL. */
  icon?: string;
}

/** A package installed before, ready for other profiles. */
export interface PackageInfo {
  package: string;
  name: string;
  version: string;
  icon?: string;
  size_bytes: number;
}

/** What came of adding an extension: its name (absent while no profile has it) and the outcome of each profile. */
export interface Added {
  name: string | null;
  outcomes: Outcome[];
}

/** A folder, a `.crx` or a `.zip` file, or a package of the library. */
export type ExtensionSource = { path: string } | { package: string };

export const extensionsApi = {
  list: (id: string) => call<ExtensionInfo[]>("extensions_list", { id }),
  library: () => call<PackageInfo[]>("extensions_library"),
  /** The system's dialog for a file or a folder; null: nothing was chosen. */
  choose: (folder: boolean, title: string) => call<string | null>("extensions_choose", { folder, title }),
  install: (ids: string[], source: ExtensionSource, force: boolean, operation?: string) =>
    call<Added>("extensions_install", { ids, source, force, operation }),
  update: (ids: string[], extension: string, switches: { enabled?: boolean; pinned?: boolean }, force: boolean) =>
    call<Outcome[]>("extensions_update", { ids, extension, switches, force }),
  remove: (ids: string[], extension: string, force: boolean) => call<Outcome[]>("extensions_remove", { ids, extension, force }),
};
