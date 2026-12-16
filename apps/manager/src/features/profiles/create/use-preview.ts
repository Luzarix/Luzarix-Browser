import * as React from "react";
import { fingerprintApi } from "@/shared/api/fingerprint";
import { asCommandError } from "@/shared/api/invoke";
import type { CommandError, FingerprintRequest, GeneratedFingerprint } from "@/shared/api/types";

export interface Preview {
  loading: boolean;
  result: GeneratedFingerprint | null;
  error: CommandError | null;
  /** A new model for the same settings (a fresh seed). */
  regenerate: () => void;
}

interface Entry {
  key: string;
  result: GeneratedFingerprint | null;
  error: CommandError | null;
}

/** Settings settle this long before a model is asked for. */
const SETTLE_MS = 200;

/** The model the settings give, asked for again whenever they change (and on «Regenerate»). */
export function usePreview(request: FingerprintRequest, enabled: boolean): Preview {
  const [round, setRound] = React.useState(0);
  const [entry, setEntry] = React.useState<Entry | null>(null);
  const key = `${JSON.stringify(request)}#${round}`;
  React.useEffect(() => {
    if (!enabled) return;
    let live = true;
    const timer = window.setTimeout(async () => {
      try {
        const result = await fingerprintApi.generate(request);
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
  return {
    loading: enabled && current === null,
    result: current?.result ?? null,
    error: current?.error ?? null,
    regenerate: () => setRound((value) => value + 1),
  };
}
