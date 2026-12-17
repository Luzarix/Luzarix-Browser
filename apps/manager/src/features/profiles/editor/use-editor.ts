import * as React from "react";
import { editorApi } from "@/shared/api/editor";
import { fingerprintApi } from "@/shared/api/fingerprint";
import { asCommandError } from "@/shared/api/invoke";
import type { CommandError, OsName, Profile, ProfileInfo, ValidationReport } from "@/shared/api/types";
import { isLocked, setAt, toggleLock } from "./paths";
import { locksAfter, regenerateRequest, withLocked } from "./regenerate";
import { changedSections } from "./sections";
import { useReport } from "./use-report";

export type Busy = "loading" | "regenerating" | "saving" | null;

export interface Editor {
  info: ProfileInfo | null;
  draft: Profile | null;
  report: ValidationReport | null;
  error: CommandError | null;
  busy: Busy;
  dirty: boolean;
  /** The model and the noise change only while the profile is stopped. */
  running: boolean;
  /** Sets a field; a field of the model set by hand becomes fixed (ADR 0009). */
  edit: (path: string, value: unknown) => void;
  toggleLock: (path: string) => void;
  /** A new model and noise for the profile (on `os` when given), its fixed fields kept. */
  regenerate: (os?: OsName) => Promise<void>;
  /** Saves the changed sections; true when saved. */
  save: () => Promise<boolean>;
}

/** One profile as read and as edited. */
interface Loaded {
  id: string;
  info: ProfileInfo | null;
  draft: Profile | null;
  error: CommandError | null;
}

type Update = (change: (loaded: Loaded) => Loaded) => void;

/** The editor of profile `id` (null: closed): the profile as read, the draft, the validator's report, actions. */
export function useEditor(id: string | null): Editor {
  const [loaded, setLoaded] = React.useState<Loaded | null>(null);
  const [working, setWorking] = React.useState<Busy>(null);
  React.useEffect(() => {
    if (!id) return;
    let live = true;
    editorApi.get(id).then(
      (info) => {
        if (live) setLoaded({ id, info, draft: info.profile, error: null });
      },
      (thrown) => {
        if (live) setLoaded({ id, info: null, draft: null, error: asCommandError(thrown) });
      },
    );
    return () => {
      live = false;
    };
  }, [id]);
  const current = loaded && loaded.id === id ? loaded : null;
  const update = React.useCallback<Update>((change) => setLoaded((value) => (value ? change(value) : value)), []);
  const report = useReport(current?.draft ?? null, current?.info ?? null);
  const actions = editorActions(current, update, setWorking);
  const { info = null, draft = null, error = null } = current ?? {};
  const dirty = !!info && !!draft && Object.keys(changedSections(info.profile, draft)).length > 0;
  const running = !!info && info.status !== "stopped" && info.status !== "crashed";
  const busy: Busy = id && !current ? "loading" : working;
  return { info, draft, report, error, busy, dirty, running, ...actions };
}

function editDraft(update: Update, change: (draft: Profile) => Profile) {
  update((value) => (value.draft ? { ...value, draft: change(value.draft) } : value));
}

function editorActions(current: Loaded | null, update: Update, setWorking: (busy: Busy) => void) {
  const fail = (thrown: unknown) => update((value) => ({ ...value, error: asCommandError(thrown) }));
  const edit = (path: string, value: unknown) =>
    editDraft(update, (draft) => {
      const next = setAt(draft, path, value);
      const locks = draft.locks ?? [];
      return path.startsWith("device") && !isLocked(locks, path) ? { ...next, locks: toggleLock(locks, path) } : next;
    });
  const lock = (path: string) => editDraft(update, (draft) => ({ ...draft, locks: toggleLock(draft.locks ?? [], path) }));
  const regenerate = async (os?: OsName) => {
    const { draft, info } = current ?? {};
    if (!draft || !info) return;
    setWorking("regenerating");
    try {
      const locks = draft.locks ?? [];
      const generated = await fingerprintApi.generate(regenerateRequest(draft, locks, os, info.state.resolved?.exit?.country));
      const next = { ...withLocked(draft, generated, locks), locks: locksAfter(draft, generated, locks) };
      update((value) => ({ ...value, draft: next, error: null }));
    } catch (thrown) {
      fail(thrown);
    } finally {
      setWorking(null);
    }
  };
  const save = async () => {
    const { draft, info } = current ?? {};
    if (!draft || !info) return false;
    setWorking("saving");
    try {
      const saved = await editorApi.save(info.profile.id, info.profile.revision, changedSections(info.profile, draft));
      update((value) => ({ ...value, info: saved, draft: saved.profile, error: null }));
      return true;
    } catch (thrown) {
      fail(thrown);
      return false;
    } finally {
      setWorking(null);
    }
  };
  return { edit, toggleLock: lock, regenerate, save };
}
