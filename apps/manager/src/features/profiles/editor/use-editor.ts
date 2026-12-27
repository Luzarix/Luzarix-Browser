import * as React from "react";
import { editorApi } from "@/shared/api/editor";
import { fingerprintApi } from "@/shared/api/fingerprint";
import { asCommandError } from "@/shared/api/invoke";
import type { CommandError, OsName, Profile, ProfileInfo, ValidationReport } from "@/shared/api/types";
import { useExtensionChanges } from "../extensions/use-changes";
import { toggleLock, withValue } from "./paths";
import { generateOfAnyKind, locksAfter, regenerateRequest, withLocked } from "./regenerate";
import { changedSections, rebased } from "./sections";
import { useReport } from "./use-report";

export type Busy = "loading" | "regenerating" | "saving" | null;

/** The sections the tabs of fields edit; a profile still being made has no model until one is generated. */
export type EditedSections = Pick<Profile, "locale" | "network" | "start" | "behavior" | "automation" | "locks"> & { device?: Profile["device"] };

/** What the tabs of fields work with: the editor of a profile, or a profile still being made. */
export interface FieldsEditor {
  /** The profile as stored; null while it does not exist. */
  info: ProfileInfo | null;
  draft: EditedSections | null;
  report: ValidationReport | null;
  busy: Busy;
  /** The model and the seed change only while the profile is stopped. */
  running: boolean;
  /** Sets a field; a field of the model set by hand becomes fixed (ADR 0009). */
  edit: (path: string, value: unknown) => void;
  toggleLock: (path: string) => void;
  /** A new model and seed for the profile (on `os` when given), its fixed fields kept. */
  regenerate: (os?: OsName) => Promise<void>;
}

export interface Editor extends FieldsEditor {
  draft: Profile | null;
  error: CommandError | null;
  dirty: boolean;
  /** Saves the changed sections; true when saved. */
  save: () => Promise<boolean>;
  /** Goes on from the profile as stored now, after a change made beside the draft; what was edited stays. */
  reread: () => Promise<void>;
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
  const reread = React.useCallback(async () => {
    if (id) await editorApi.get(id).then((info) => update((value) => renewed(value, info)), () => undefined);
  }, [id, update]);
  // The service writes the extensions that are on into the profile, which gives it a new revision.
  useExtensionChanges(id, () => void reread());
  const report = useReport(current?.draft ?? null, current?.info?.state.resolved?.exit?.country, current?.info?.profile.id);
  const actions = editorActions(current, update, setWorking);
  const { info = null, draft = null, error = null } = current ?? {};
  const dirty = !!info && !!draft && Object.keys(changedSections(info.profile, draft)).length > 0;
  const running = !!info && info.status !== "stopped" && info.status !== "crashed";
  const busy: Busy = id && !current ? "loading" : working;
  return { info, draft, report, error, busy, dirty, running, reread, ...actions };
}

function renewed(value: Loaded, info: ProfileInfo): Loaded {
  if (!value.info || !value.draft || value.id !== info.profile.id || info.profile.revision < value.info.profile.revision) return value;
  return { ...value, info, draft: rebased(value.info.profile, value.draft, info.profile) };
}

function editDraft(update: Update, change: (draft: Profile) => Profile) {
  update((value) => (value.draft ? { ...value, draft: change(value.draft) } : value));
}

function editorActions(current: Loaded | null, update: Update, setWorking: (busy: Busy) => void) {
  const fail = (thrown: unknown) => update((value) => ({ ...value, error: asCommandError(thrown) }));
  const edit = (path: string, value: unknown) => editDraft(update, (draft) => withValue(draft, path, value));
  const lock = (path: string) => editDraft(update, (draft) => ({ ...draft, locks: toggleLock(draft.locks ?? [], path) }));
  const regenerate = async (os?: OsName) => {
    const { draft, info } = current ?? {};
    if (!draft || !info) return;
    setWorking("regenerating");
    try {
      const locks = draft.locks ?? [];
      const generated = await generateOfAnyKind(regenerateRequest(draft, locks, os, info.state.resolved?.exit?.country), fingerprintApi.generate);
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
