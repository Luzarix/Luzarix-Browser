/** Bulk actions the window follows (`src-tauri/src/service/operations.rs`). */

import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { call } from "./invoke";
import type { Progress } from "./types";

export const operationsApi = {
  /** Profiles not begun yet are skipped (their outcome is `cancelled`); `false` when the action already ended. */
  cancel: (operation: string) => call<boolean>("bulk_cancel", { operation }),
  progress: (handler: (progress: Progress) => void): Promise<UnlistenFn> =>
    listen<Progress>("bulk-progress", (event) => handler(event.payload)),
};
