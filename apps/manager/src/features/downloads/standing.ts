/** What the indicator of the title bar says: the engine on its way first, then the program's update. Pure functions. */

import type { UpdateStage } from "@/shared/api/program";
import type { CommandError } from "@/shared/api/types";
import { installError, installPercent, isUnderWay, type EngineView } from "@/shared/lib/engine-view";
import { percent } from "@/shared/lib/program-update";
import type { Hue } from "@/shared/ui/icon-plate";

export interface Standing {
  kind: "engine" | "unpacking" | "looking" | "failed" | "missing" | "arrived" | "program" | "available" | "ready" | "rest";
  hue?: Hue;
  /** Of what is under way, 0-100; null while it cannot be told; absent when nothing is. */
  percent?: number | null;
  /** Bytes here and in all, of a download. */
  amount?: { done: number; total?: number };
  version?: string;
  error?: CommandError;
}

function ofEngine(view: EngineView, engines: string[]): Standing | null {
  const { state } = view;
  if (!state) return null;
  const share = { hue: "brand" as const, percent: installPercent(state), version: state.version };
  if (state.stage === "downloading") return { kind: "engine", ...share, amount: { done: state.done_bytes, total: state.total_bytes } };
  // A look at the channel for an update is not worth a word.
  if (isUnderWay(state) && (state.stage === "unpacking" || state.missing)) return { kind: state.stage === "unpacking" ? "unpacking" : "looking", ...share };
  const error = installError(state);
  if (error && state.missing) return { kind: "failed", hue: "danger", error };
  if (state.missing && engines.length === 0) return { kind: "missing", hue: "warning" };
  return null;
}

function ofProgram(update: UpdateStage | undefined): Standing | null {
  switch (update?.stage) {
    case "downloading":
      return { kind: "program", hue: "brand", percent: percent(update), version: update.version, amount: { done: update.done, total: update.total ?? undefined } };
    case "ready":
      return { kind: "ready", hue: "success", version: update.version };
    case "available":
      return { kind: "available", hue: "brand", version: update.version };
    default:
      return null;
  }
}

/** The one thing worth the place. `fresh`: an engine has arrived a moment ago; `engines`: the installed ones, newest first.
 * Null when nothing is known. */
export function standing(view: EngineView, update: UpdateStage | undefined, fresh: boolean, engines: string[]): Standing | null {
  const engine = ofEngine(view, engines);
  if (engine) return engine;
  if (fresh) return { kind: "arrived", hue: "success", version: view.state?.version };
  return ofProgram(update) ?? (engines[0] ? { kind: "rest", version: engines[0] } : null);
}

/** Megabytes as people read them: one decimal below ten. */
export function megabytes(bytes: number, language: string): string {
  const value = bytes / (1024 * 1024);
  const digits = value < 10 && value > 0 ? 1 : 0;
  return new Intl.NumberFormat(language, { minimumFractionDigits: digits, maximumFractionDigits: digits }).format(value);
}

/** Whole minutes left at this speed, 0 for less than one; null while it cannot be told. */
export function minutesLeft(amount: Standing["amount"], speed: number | null): number | null {
  if (!amount?.total || !speed) return null;
  const seconds = (amount.total - amount.done) / speed;
  return seconds < 50 ? 0 : Math.round(seconds / 60);
}
