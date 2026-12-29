/** `engines` group: the installed engines and the installation under way. */

import type { EngineInfo, EngineInstallState } from "./engine-types";
import { call } from "./invoke";

export const enginesApi = {
  /** Newest first, and how far each has come. */
  list: () => call<{ engines: EngineInfo[] }>("engines_list").then((list) => list.engines),
  installState: () => call<EngineInstallState>("engines_install_state"),
  /** Installs the newest release; resolves when it is there. How it goes follows as events. */
  install: () => call<null>("engines_install"),
  /** Ends the download that runs now; false when none does. */
  cancelInstall: () => call<boolean>("engines_cancel_install"),
};
