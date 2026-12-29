import * as React from "react";
import { fingerprintApi } from "@/shared/api/fingerprint";
import { asCommandError } from "@/shared/api/invoke";
import type { CommandError, FingerprintRequest, OsName } from "@/shared/api/types";
import { useLatest } from "@/shared/lib/hooks";
import { toggleLock, withValue } from "../editor/paths";
import type { FieldsEditor } from "../editor/use-editor";
import { useReport } from "../editor/use-report";
import { rerouted } from "../route/route";
import { answered, asked, NOTHING_MADE, type Making } from "./making";

/** A profile still being made, as the editor's tabs edit it. */
export interface MakingEditor extends FieldsEditor {
  draft: Making;
  /** Whether the shown model is the one of the settings: nothing is on its way and nothing went wrong. */
  ready: boolean;
  /** Why these settings gave no model. */
  error: CommandError | null;
}

/** Settings settle this long before a model is asked for. */
const SETTLE_MS = 200;

interface Options {
  request: FingerprintRequest;
  /** The dialog is open; each time it opens the profile begins anew. */
  open: boolean;
  /** Whether a model is needed at all (many profiles get theirs from the service). */
  models: boolean;
  /** Another system was chosen among the fields. */
  onOs: (os: OsName) => void;
}

/** Runs `ask` once `key` has settled while `waits`; `ask` learns whether its answer is still wanted. */
function useSettled(waits: boolean, key: string, ask: (wanted: () => boolean) => Promise<void>) {
  const latest = useLatest(ask);
  React.useEffect(() => {
    if (!waits) return;
    let live = true;
    const timer = window.setTimeout(() => void latest.current(() => live), SETTLE_MS);
    return () => {
      live = false;
      window.clearTimeout(timer);
    };
  }, [waits, key, latest]);
}

/** The profile as made so far, a new model asked for whenever what it must fit changes, or on "Regenerate". */
export function useMaking({ request, open, models, onOs }: Options): MakingEditor {
  const [draft, setDraft] = React.useState<Making>(NOTHING_MADE);
  const [answer, setAnswer] = React.useState<{ key: string; error: CommandError | null } | null>(null);
  const [round, setRound] = React.useState(0);
  const [wasOpen, setWasOpen] = React.useState(open);
  if (open !== wasOpen) {
    setWasOpen(open);
    if (open) {
      setDraft(NOTHING_MADE);
      setAnswer(null);
    }
  }
  const key = `${JSON.stringify(request)}#${round}`;
  const answeredNow = answer?.key === key;
  const waits = open && models && !answeredNow;
  // An edit asks for nothing by itself: the next request takes what is fixed by then.
  useSettled(waits, key, async (wanted) => {
    try {
      const generated = await fingerprintApi.generate(asked(draft, request));
      if (!wanted()) return;
      setDraft((current) => answered(current, request, generated));
      setAnswer({ key, error: null });
    } catch (thrown) {
      if (wanted()) setAnswer({ key, error: asCommandError(thrown) });
    }
  });
  const report = useReport({ ...draft, network: rerouted(draft.network, request.tor ? { tor: {} } : { proxy: request.proxy }) }, request.country);
  const error = answeredNow ? answer.error : null;
  return {
    info: null, draft, report, error, running: false,
    ready: answeredNow && !error && draft.device !== undefined,
    busy: waits ? (draft.device ? "regenerating" : "loading") : null,
    edit: (path, value) => setDraft((current) => withValue(current, path, value)),
    toggleLock: (path) => setDraft((current) => ({ ...current, locks: toggleLock(current.locks, path) })),
    regenerate: async (os) => {
      if (os) onOs(os);
      setRound((value) => value + 1);
    },
  };
}
