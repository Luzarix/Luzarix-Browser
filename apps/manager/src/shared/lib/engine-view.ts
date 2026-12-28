/** The installation of the engine as the window follows it. Pure functions. */

import type { EngineInstallState, InstallStage } from "@/shared/api/engine-types";
import type { CommandError, Notice } from "@/shared/api/types";
import { sampled, type Sample } from "./rate";

export interface EngineView {
  /** Null: not known, or a service that does not tell. */
  state: EngineInstallState | null;
  /** Bytes of the download at their times. */
  samples: Sample[];
  /** Somebody waits for the engine: a started profile, or who pressed the button. */
  wanted: boolean;
  /** Installations that failed while somebody waited for them, or the first of all: the window speaks up. */
  failures: number;
  /** An engine has arrived while the window was open. */
  arrived: boolean;
}

export const NO_ENGINE_VIEW: EngineView = { state: null, samples: [], wanted: false, failures: 0, arrived: false };

const UNDER_WAY: InstallStage[] = ["checking", "downloading", "unpacking"];

export function isUnderWay(state: EngineInstallState | null): boolean {
  return state !== null && UNDER_WAY.includes(state.stage);
}

/** How much of the stage is done, 0-100; null while it cannot be told. */
export function installPercent(state: EngineInstallState | null): number | null {
  if (!state?.total_bytes || !isUnderWay(state)) return null;
  return Math.min(100, Math.floor((state.done_bytes / state.total_bytes) * 100));
}

/** Why the last installation failed; null for one that somebody ended. */
export function installError(state: EngineInstallState | null): CommandError | null {
  if (state?.stage !== "failed" || !state.error || state.error.data.detail === "cancelled") return null;
  const { message, data } = state.error;
  return { kind: data.kind, message, detail: data.detail };
}

function moved(view: EngineView, state: EngineInstallState, now: number): EngineView {
  const failed = installError(state) !== null && (view.wanted || (state.missing && view.failures === 0));
  const ended = state.stage === "failed" || state.stage === "installed";
  return {
    state,
    samples: state.stage === "downloading" ? sampled(view.samples, { at: now, bytes: state.done_bytes }) : [],
    wanted: view.wanted && !ended,
    failures: view.failures + (failed ? 1 : 0),
    arrived: state.stage === "installed",
  };
}

/** The view after a batch of events; the same one when none is about the engine. */
export function followed(view: EngineView, notices: Notice[], now: number): EngineView {
  return notices.reduce((current, { method, params }) => {
    if (method === "engine.install_state") return moved(current, params as unknown as EngineInstallState, now);
    if (method === "profile.state" && params.waiting_for === "engine" && !current.wanted) return { ...current, wanted: true };
    return current;
  }, view);
}
