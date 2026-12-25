/** The Transfer and Import dialogs' rules: recipient codes, a strong password, file names, sizes. */

import type { ExportInclude, ExportPreview, ImportPreview } from "@/shared/api/transfer";
import type { Notice } from "@/shared/api/types";

const RECIPIENT = /^lbr1[02-9ac-hj-np-z]{20,200}$/;

/** Recipient codes from text (one per line, or separated by spaces or commas); the parts that are not codes. */
export function recipientCodes(text: string): { codes: string[]; invalid: string[] } {
  const parts = [...new Set(text.split(/[\s,;]+/).filter(Boolean))];
  return { codes: parts.filter((part) => RECIPIENT.test(part)), invalid: parts.filter((part) => !RECIPIENT.test(part)) };
}

/** Letters and digits that cannot be mistaken for each other when read out or retyped. */
const ALPHABET = "abcdefghjkmnpqrstuvwxyz23456789";

/** Six groups of four (about 118 bits), e.g. `k7mp-x2wq-…`; `random` fills bytes (the browser's crypto). */
export function strongPassword(random: (bytes: Uint8Array) => Uint8Array = (bytes) => crypto.getRandomValues(bytes)): string {
  // Bytes from 248 up are dropped, so every character is equally likely (248 = 8 × 31).
  const letters: string[] = [];
  while (letters.length < 24) {
    for (const byte of random(new Uint8Array(32))) {
      if (byte < 248 && letters.length < 24) letters.push(ALPHABET[byte % ALPHABET.length]);
    }
  }
  return Array.from({ length: 6 }, (_, group) => letters.slice(group * 4, group * 4 + 4).join("")).join("-");
}

/** `<profile> <date>` for one profile, `<count> profiles <date>` for several (the extension is added on save). */
export function transferFileName(names: string[], countLabel: string, now: Date): string {
  const date = now.toISOString().slice(0, 10);
  return `${names.length === 1 ? names[0] : countLabel} ${date}`;
}

/** A size in KB / MB / GB with one decimal from 10 down. */
export function sizeText(bytes: number): string {
  const units = ["B", "KB", "MB", "GB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value >= 10 || unit === 0 ? Math.round(value) : value.toFixed(1)} ${units[unit]}`;
}

/** The newest progress of the file whose path ends with `file`, in whole per cent; null when the events do not speak of it. */
export function percentOf(notices: Notice[], method: string, file: string): number | null {
  const of = notices.findLast((notice) => notice.method === method && String(notice.params.path).endsWith(file));
  const [done, total] = [Number(of?.params.done_bytes), Number(of?.params.total_bytes)];
  return total > 0 ? Math.min(100, Math.floor((done / total) * 100)) : null;
}

/** Every part of a previewed profile together. */
export function profileSize(profile: ImportPreview["profiles"][number]): number {
  return Object.values(profile.parts).reduce((sum, size) => sum + size, 0);
}

/** The sizes of several profiles together, by part and by site. */
export interface Totals {
  parts: Record<string, number>;
  sites: [string, number][];
}

function add(into: Record<string, number>, from: Record<string, number>) {
  for (const [key, size] of Object.entries(from)) into[key] = (into[key] ?? 0) + size;
}

export function totalsOf(preview: ExportPreview): Totals {
  const parts: Record<string, number> = {};
  const sites: Record<string, number> = {};
  for (const profile of preview.profiles) {
    add(parts, profile.parts);
    add(sites, profile.sites ?? {});
  }
  return { parts, sites: Object.entries(sites).sort(([, a], [, b]) => b - a) };
}

/** Parts that always travel. */
const ALWAYS = ["passport", "state", "key", "site_data"];

/** About how large the chosen parts are without the sites left out (before the file is compressed). */
export function chosenSize(totals: Totals, include: ExportInclude, excluded: ReadonlySet<string>): number {
  const chosen = [...ALWAYS, ...Object.entries(include).filter(([, on]) => on).map(([part]) => part)];
  const all = chosen.reduce((sum, part) => sum + (totals.parts[part] ?? 0), 0);
  const left = totals.sites.reduce((sum, [site, size]) => sum + (excluded.has(site) ? size : 0), 0);
  return Math.max(0, all - left);
}
