/** Shapes of the `engines` group as the window uses them. */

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
