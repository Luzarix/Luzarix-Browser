/** The program itself: its version, its updates and the files the system opens with it (`src-tauri/src/program/`). */

import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { call } from "./invoke";

export type UpdateMode = "auto" | "ask" | "off";

/** Where an update stands. `off`: this build knows of no releases. */
export type UpdateStage =
  | { stage: "off" | "unknown" | "checking" | "latest" }
  | { stage: "available"; version: string; notes: string | null }
  | { stage: "downloading"; version: string; done: number; total: number | null }
  | { stage: "ready"; version: string }
  | { stage: "failed"; message: string };

export interface ProgramView {
  version: string;
  /** Whether everything is kept in a folder beside the program. */
  portable: boolean;
  preferences: { updates: UpdateMode };
  update: UpdateStage;
}

export const programApi = {
  info: () => call<ProgramView>("program_info"),
  setMode: (updates: UpdateMode) => call<null>("program_preferences", { preferences: { updates } }),
  /** Looks for a newer version; with automatic updates it is downloaded at once. */
  check: () => call<null>("program_check"),
  download: () => call<null>("program_download"),
  /** Installs the downloaded version now; the manager closes and opens again. */
  install: () => call<null>("program_install"),
  stage: (handler: (stage: UpdateStage) => void): Promise<UnlistenFn> =>
    listen<UpdateStage>("program-update", (event) => handler(event.payload)),
  /** Transfer files opened with the manager that no window has taken yet. */
  openedFiles: () => call<string[]>("opened_files"),
  onFilesOpened: (handler: () => void): Promise<UnlistenFn> => listen("files-opened", () => handler()),
};
