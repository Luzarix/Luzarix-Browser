import * as React from "react";
import { systemLanguage, translate, translatePlural, type Language, type Vars } from "./catalog";

const STORAGE_KEY = "luzarix-browser-manager.language";

export interface I18n {
  language: Language;
  setLanguage: (language: Language) => void;
  /** Text of a key. */
  t: (key: string, vars?: Vars) => string;
  /** Plural form of a key for `count`. */
  tp: (key: string, count: number, vars?: Vars) => string;
}

const I18nContext = React.createContext<I18n | null>(null);

function initialLanguage(): Language {
  try {
    const stored = window.localStorage.getItem(STORAGE_KEY);
    if (stored === "en" || stored === "ru") return stored;
  } catch {
    // No storage: the system language.
  }
  return systemLanguage(navigator.languages);
}

/** The language of the window: chosen by the user, otherwise the system's. */
export function I18nProvider({ children }: { children: React.ReactNode }) {
  const [language, setState] = React.useState<Language>(initialLanguage);
  const value = React.useMemo<I18n>(() => {
    const setLanguage = (next: Language) => {
      setState(next);
      try {
        window.localStorage.setItem(STORAGE_KEY, next);
      } catch {
        // Remembered for this run only.
      }
    };
    return {
      language,
      setLanguage,
      t: (key, vars) => translate(language, key, vars),
      tp: (key, count, vars) => translatePlural(language, key, count, vars),
    };
  }, [language]);
  React.useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);
  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n(): I18n {
  const value = React.useContext(I18nContext);
  if (!value) throw new Error("useI18n outside I18nProvider");
  return value;
}
