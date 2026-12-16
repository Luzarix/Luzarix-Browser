import { describe, expect, it } from "vitest";
import { CATALOGS, LANGUAGES, systemLanguage, translate, translatePlural, type Language } from "./catalog";

const PLURAL = /_(zero|one|two|few|many|other)$/;

function bases(language: Language): Set<string> {
  return new Set(Object.keys(CATALOGS[language]).map((key) => key.replace(PLURAL, "")));
}

function placeholders(text: string): string[] {
  return [...text.matchAll(/\{(\w+)\}/g)].map((match) => match[1]).sort();
}

describe("catalogues", () => {
  it("have the same keys in every language", () => {
    const english = [...bases("en")].sort();
    for (const language of LANGUAGES) expect([...bases(language)].sort()).toEqual(english);
  });

  it("have every plural form of their language", () => {
    for (const language of LANGUAGES) {
      const catalog = CATALOGS[language];
      const plural = Object.keys(catalog).filter((key) => PLURAL.test(key)).map((key) => key.replace(PLURAL, ""));
      const categories = new Intl.PluralRules(language).resolvedOptions().pluralCategories;
      for (const base of new Set(plural)) {
        for (const category of categories) expect(catalog[`${base}_${category}`], `${language} ${base}_${category}`).toBeDefined();
      }
    }
  });

  it("use the same placeholders in every language", () => {
    for (const [key, text] of Object.entries(CATALOGS.en)) {
      if (PLURAL.test(key)) continue;
      expect(placeholders(CATALOGS.ru[key]), key).toEqual(placeholders(text));
    }
  });
});

describe("translate", () => {
  it("fills placeholders and picks Russian plural forms", () => {
    expect(translate("en", "link.connected", { service: "lbd/0.1.0" })).toBe("Connected to lbd/0.1.0");
    expect(translatePlural("ru", "profiles.count", 1)).toBe("1 профиль");
    expect(translatePlural("ru", "profiles.count", 3)).toBe("3 профиля");
    expect(translatePlural("ru", "profiles.count", 11)).toBe("11 профилей");
    expect(translatePlural("en", "profiles.count", 2)).toBe("2 profiles");
  });

  it("falls back to the key", () => {
    expect(translate("ru", "no.such.key")).toBe("no.such.key");
  });

  it("takes the system language when it has a catalogue", () => {
    expect(systemLanguage(["ru-RU", "en-US"])).toBe("ru");
    expect(systemLanguage(["de-DE"])).toBe("en");
  });
});
