import * as React from "react";
import { editorApi } from "@/shared/api/editor";
import { fingerprintApi } from "@/shared/api/fingerprint";
import { asCommandError } from "@/shared/api/invoke";
import type { CommandError, FingerprintRequest, GeneratedFingerprint } from "@/shared/api/types";
import { fixedFor, NOTHING_FIXED, requestWith, resultWith, toggled, type Fixed } from "./fixed";

export interface Preview {
  loading: boolean;
  result: GeneratedFingerprint | null;
  error: CommandError | null;
  /** A new model for the same settings (a fresh seed), the fixed values kept. */
  regenerate: () => void;
  /** Field paths of the values the user fixed. */
  locks: string[];
  /** Fixes the shown value at `path`, or lets it be picked anew. */
  toggleLock: (path: string) => void;
}

interface Entry {
  key: string;
  result: GeneratedFingerprint | null;
  error: CommandError | null;
}

/** Settings settle this long before a model is asked for. */
const SETTLE_MS = 200;

/** A model for `request` with the fixed values in it, and the report of exactly that model. */
async function ask(request: FingerprintRequest, fixed: Fixed): Promise<GeneratedFingerprint> {
  const generated = await fingerprintApi.generate(requestWith(request, fixed));
  const result = resultWith(generated, fixed);
  return result === generated ? result : { ...result, report: await editorApi.validate(result.device) };
}

/** The model the settings give, asked for again whenever they change (and on «Regenerate»). */
export function usePreview(request: FingerprintRequest, enabled: boolean): Preview {
  const [round, setRound] = React.useState(0);
  const [entry, setEntry] = React.useState<Entry | null>(null);
  const [chosen, setChosen] = React.useState<Fixed>(NOTHING_FIXED);
  const [wasEnabled, setWasEnabled] = React.useState(enabled);
  if (enabled !== wasEnabled) {
    setWasEnabled(enabled);
    if (enabled) setChosen(NOTHING_FIXED);
  }
  const fixed = fixedFor(chosen, request);
  // Fixing a value changes nothing by itself: the next request reads it from here.
  const latest = React.useRef(fixed);
  React.useEffect(() => {
    latest.current = fixed;
  }, [fixed]);
  const key = `${JSON.stringify(request)}#${round}`;
  React.useEffect(() => {
    if (!enabled) return;
    let live = true;
    const timer = window.setTimeout(async () => {
      try {
        const result = await ask(request, latest.current);
        if (live) setEntry({ key, result, error: null });
      } catch (thrown) {
        if (live) setEntry({ key, result: null, error: asCommandError(thrown) });
      }
    }, SETTLE_MS);
    return () => {
      live = false;
      window.clearTimeout(timer);
    };
  }, [enabled, key, request]);
  const current = entry?.key === key ? entry : null;
  const result = current?.result ?? null;
  return {
    loading: enabled && current === null,
    result,
    error: current?.error ?? null,
    regenerate: () => setRound((value) => value + 1),
    locks: fixed.locks,
    toggleLock: (path) => {
      if (result) setChosen(toggled(chosen, request, result, path));
    },
  };
}
