/** Message catalogues: flat keys, `{name}` placeholders, plural forms as `<key>_<category>` (Intl.PluralRules). */

import en from "./en.json";
import ru from "./ru.json";

export type Language = "en" | "ru";

export const LANGUAGES: Language[] = ["en", "ru"];

/** Each language by its own name: who looks for it reads it. */
export const LANGUAGE_NAMES: Record<Language, string> = { en: "English", ru: "Русский" };

/** The country whose flag stands for each language. */
export const LANGUAGE_FLAGS: Record<Language, string> = { en: "GB", ru: "RU" };

export type Catalog = Record<string, string>;

export const CATALOGS: Record<Language, Catalog> = { en, ru };

export type Vars = Record<string, string | number>;

function fill(template: string, vars?: Vars): string {
  if (!vars) return template;
  return template.replace(/\{(\w+)\}/g, (whole, name: string) => (name in vars ? String(vars[name]) : whole));
}

/** The text of `key` in `language`; English when the language lacks it, the key itself when both do. */
export function translate(language: Language, key: string, vars?: Vars): string {
  const text = CATALOGS[language][key] ?? CATALOGS.en[key] ?? key;
  return fill(text, vars);
}

/** The plural form of `key` for `count`; `{count}` is filled in. */
export function translatePlural(language: Language, key: string, count: number, vars?: Vars): string {
  const category = new Intl.PluralRules(language).select(count);
  const catalog = CATALOGS[language];
  const form = catalog[`${key}_${category}`] !== undefined ? `${key}_${category}` : `${key}_other`;
  return translate(language, form, { count, ...vars });
}

/** The language of the system, when the manager has it. */
export function systemLanguage(tags: readonly string[]): Language {
  for (const tag of tags) {
    const base = tag.toLowerCase().split("-")[0];
    if ((LANGUAGES as string[]).includes(base)) return base as Language;
  }
  return "en";
}
