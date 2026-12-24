/** Field paths of a profile (`device.screens[0].dpr`, the validator's form): reading and writing a field of a profile
 * copy, and which fields a fixed path covers (ADR 0009: a path fixes the field and everything under it). */

import type { Finding } from "@/shared/api/types";

type Step = string | number;

/** `device.screens[0].dpr` → `["device", "screens", 0, "dpr"]`. */
export function steps(path: string): Step[] {
  return path.split(".").flatMap((part) => {
    const match = /^([a-z_]+)(?:\[(\d+)\])?$/.exec(part);
    if (!match) throw new Error(`not a field path: ${path}`);
    return match[2] === undefined ? [match[1]] : [match[1], Number(match[2])];
  });
}

/** The value at `path`, undefined when any step is missing. */
export function getAt(value: unknown, path: string): unknown {
  let current: unknown = value;
  for (const step of steps(path)) {
    if (current === null || typeof current !== "object") return undefined;
    current = (current as Record<Step, unknown>)[step];
  }
  return current;
}

/** A copy of `value` with `field` at `path`; only the objects on the way are copied. */
export function setAt<T>(value: T, path: string, field: unknown): T {
  const walk = (current: unknown, rest: Step[]): unknown => {
    if (rest.length === 0) return field;
    const [step, ...more] = rest;
    const copy = (Array.isArray(current) ? [...current] : { ...(current as object) }) as Record<Step, unknown>;
    copy[step] = walk((current as Record<Step, unknown> | undefined)?.[step], more);
    return copy;
  };
  return walk(value, steps(path)) as T;
}

/** Whether the fixed path `lock` covers `path` (the same field or one under it). */
export function covers(lock: string, path: string): boolean {
  return path === lock || path.startsWith(`${lock}.`) || path.startsWith(`${lock}[`);
}

export function isLocked(locks: readonly string[], path: string): boolean {
  return locks.some((lock) => covers(lock, path));
}

/** `locks` with `path` fixed or freed: fixing drops the paths it covers, freeing drops the ones that cover it. */
export function toggleLock(locks: readonly string[], path: string): string[] {
  const next = isLocked(locks, path)
    ? locks.filter((lock) => !covers(lock, path))
    : [...locks.filter((lock) => !covers(path, lock)), path];
  return [...new Set(next)].sort();
}

/** The draft with `value` at `path`; a field of the model set by hand becomes fixed. */
export function withValue<T extends { locks?: string[] }>(draft: T, path: string, value: unknown): T {
  const next = setAt(draft, path, value);
  const locks = draft.locks ?? [];
  return path.startsWith("device") && !isLocked(locks, path) ? { ...next, locks: toggleLock(locks, path) } : next;
}

/** The findings about the field at `path` or a field under it. */
export function findingsAt(findings: readonly Finding[], path: string): Finding[] {
  return findings.filter((finding) => covers(path, finding.field));
}
