import * as React from "react";
import { asCommandError } from "@/shared/api/invoke";
import { serviceApi } from "@/shared/api/service";
import { settingsApi } from "@/shared/api/settings";
import type { CommandError, ServiceSettings } from "@/shared/api/types";

export interface SettingsState {
  stored: ServiceSettings | null;
  draft: ServiceSettings | null;
  error: CommandError | null;
  saving: boolean;
  dirty: boolean;
  /** Installed engine versions, newest first. */
  engines: string[];
  /** Version of the Widevine module the engines get now. */
  widevine: string | null;
  /** Grows at every reset and save: the form's text boxes start again from the draft. */
  round: number;
  change: (update: (draft: ServiceSettings) => ServiceSettings) => void;
  reset: () => void;
  save: () => Promise<boolean>;
}

type Setter<T> = React.Dispatch<React.SetStateAction<T>>;

/** Reads the settings and the installed engines once. */
function useInitialRead(setStored: Setter<ServiceSettings | null>, setDraft: Setter<ServiceSettings | null>,
  setError: Setter<CommandError | null>, setEngines: Setter<string[]>, setWidevine: Setter<string | null>) {
  React.useEffect(() => {
    let live = true;
    serviceApi.info().then(
      (view) => {
        if (!live) return;
        setEngines(view.status.engines);
        setWidevine(view.status.widevine ?? null);
      },
      () => undefined,
    );
    settingsApi.get().then(
      (read) => {
        if (!live) return;
        setStored(read);
        setDraft(read);
      },
      (thrown) => {
        if (live) setError(asCommandError(thrown));
      },
    );
    return () => {
      live = false;
    };
  }, [setDraft, setEngines, setError, setStored, setWidevine]);
}

/** The service's settings as stored and as being edited; Save replaces them whole. */
export function useSettings(): SettingsState {
  const [stored, setStored] = React.useState<ServiceSettings | null>(null);
  const [draft, setDraft] = React.useState<ServiceSettings | null>(null);
  const [error, setError] = React.useState<CommandError | null>(null);
  const [saving, setSaving] = React.useState(false);
  const [engines, setEngines] = React.useState<string[]>([]);
  const [widevine, setWidevine] = React.useState<string | null>(null);
  const [round, setRound] = React.useState(0);
  useInitialRead(setStored, setDraft, setError, setEngines, setWidevine);
  const save = async () => {
    if (!draft) return false;
    setSaving(true);
    try {
      const saved = await settingsApi.set(draft);
      setStored(saved);
      setDraft(saved);
      setRound((value) => value + 1);
      setError(null);
      return true;
    } catch (thrown) {
      setError(asCommandError(thrown));
      return false;
    } finally {
      setSaving(false);
    }
  };
  const reset = () => {
    setDraft(stored);
    setRound((value) => value + 1);
  };
  const dirty = !!stored && !!draft && JSON.stringify(stored) !== JSON.stringify(draft);
  const change = (update: (current: ServiceSettings) => ServiceSettings) =>
    setDraft((current) => (current ? update(current) : current));
  return { stored, draft, error, saving, dirty, engines, widevine, round, change, reset, save };
}
