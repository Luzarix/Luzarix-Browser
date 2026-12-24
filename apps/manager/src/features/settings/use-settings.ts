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
  /** The Google components the engines get now. */
  components: EngineComponents;
  /** Grows at every reset and save: the form's text boxes start again from the draft. */
  round: number;
  /** Reads the settings again after a failure. */
  reload: () => void;
  change: (update: (draft: ServiceSettings) => ServiceSettings) => void;
  reset: () => void;
  save: () => Promise<boolean>;
}

/** Version of the Widevine module and the language packs of on-device translation; none before their download. */
export interface EngineComponents {
  widevine: string | null;
  packs: string[];
}

type Setter<T> = React.Dispatch<React.SetStateAction<T>>;

/** Reads the settings and the installed engines, again at every new attempt. */
function useInitialRead(attempt: number, setStored: Setter<ServiceSettings | null>, setDraft: Setter<ServiceSettings | null>,
  setError: Setter<CommandError | null>, setEngines: Setter<string[]>, setComponents: Setter<EngineComponents>) {
  React.useEffect(() => {
    let live = true;
    serviceApi.info().then(
      (view) => {
        if (!live) return;
        setEngines(view.status.engines);
        setComponents({ widevine: view.status.widevine ?? null, packs: view.status.translation_models?.language_packs ?? [] });
      },
      () => undefined,
    );
    settingsApi.get().then(
      (read) => {
        if (!live) return;
        setStored(read);
        setDraft(read);
        setError(null);
      },
      (thrown) => {
        if (live) setError(asCommandError(thrown));
      },
    );
    return () => {
      live = false;
    };
  }, [attempt, setComponents, setDraft, setEngines, setError, setStored]);
}

/** The service's settings as stored and as being edited; Save replaces them whole. */
export function useSettings(): SettingsState {
  const [stored, setStored] = React.useState<ServiceSettings | null>(null);
  const [draft, setDraft] = React.useState<ServiceSettings | null>(null);
  const [error, setError] = React.useState<CommandError | null>(null);
  const [saving, setSaving] = React.useState(false);
  const [engines, setEngines] = React.useState<string[]>([]);
  const [components, setComponents] = React.useState<EngineComponents>({ widevine: null, packs: [] });
  const [round, setRound] = React.useState(0);
  const [attempt, setAttempt] = React.useState(0);
  useInitialRead(attempt, setStored, setDraft, setError, setEngines, setComponents);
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
  const reload = () => setAttempt((value) => value + 1);
  const dirty = !!stored && !!draft && JSON.stringify(stored) !== JSON.stringify(draft);
  const change = (update: (current: ServiceSettings) => ServiceSettings) =>
    setDraft((current) => (current ? update(current) : current));
  return { stored, draft, error, saving, dirty, engines, components, round, reload, change, reset, save };
}
