/** Formats of the window: times relative to now, country flags. */

const UNITS: [Intl.RelativeTimeFormatUnit, number][] = [
  ["year", 365 * 24 * 3600],
  ["month", 30 * 24 * 3600],
  ["week", 7 * 24 * 3600],
  ["day", 24 * 3600],
  ["hour", 3600],
  ["minute", 60],
];

/** `5 minutes ago`, `вчера`; `null` for a time that cannot be read. */
export function relativeTime(iso: string, language: string, now: number = Date.now()): string | null {
  const then = Date.parse(iso);
  if (Number.isNaN(then)) return null;
  const seconds = Math.round((then - now) / 1000);
  const format = new Intl.RelativeTimeFormat(language, { numeric: "auto" });
  for (const [unit, size] of UNITS) {
    if (Math.abs(seconds) >= size) return format.format(Math.round(seconds / size), unit);
  }
  return format.format(0, "minute");
}

/** A local date and time. */
export function dateTime(iso: string, language: string): string {
  const then = Date.parse(iso);
  if (Number.isNaN(then)) return iso;
  return new Intl.DateTimeFormat(language, { dateStyle: "medium", timeStyle: "short" }).format(then);
}

/** A local day without its year: `January 3`, `3 января`. */
export function dayAndMonth(iso: string, language: string): string {
  const then = Date.parse(iso);
  if (Number.isNaN(then)) return iso;
  return new Intl.DateTimeFormat(language, { day: "numeric", month: "long" }).format(then);
}

/** The flag emoji of a two-letter country code (`DE` → 🇩🇪); empty for anything else. */
export function flag(country: string): string {
  if (!/^[A-Za-z]{2}$/.test(country)) return "";
  const base = 0x1f1e6 - "A".charCodeAt(0);
  return String.fromCodePoint(...[...country.toUpperCase()].map((letter) => base + letter.charCodeAt(0)));
}
