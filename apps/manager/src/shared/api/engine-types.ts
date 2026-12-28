/** Shapes of the `engines` group as the window uses them. */

export type InstallStage = "idle" | "checking" | "downloading" | "unpacking" | "installed" | "failed";

/** Where the installation of an engine stands, or how the last one ended (`engines.install_state`). */
export interface EngineInstallState {
  stage: InstallStage;
  /** Absent before the release channel has answered. */
  version?: string;
  build?: number;
  /** Of this stage: received while it downloads, written while it is unpacked. */
  done_bytes: number;
  total_bytes?: number;
  /** No engine is installed: started profiles wait for this one. */
  missing: boolean;
  error?: { message: string; data: { kind: string; detail?: string } };
}

/** One installed engine (`engines.list`). */
export interface EngineInfo {
  version: string;
  /** Build number of a release: another one of the same version is a repair. */
  build?: number;
  channel: "release" | "dev";
  /** How many profiles a release has reached, and when it reaches all of them. */
  rollout?: { percent: number; everybody_at?: string };
  /** The release was taken back; the reason is an English sentence. */
  withdrawn?: { reason?: string };
}
