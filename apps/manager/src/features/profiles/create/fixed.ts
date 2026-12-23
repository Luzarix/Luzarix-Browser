/** Values of the shown fingerprint fixed before the profile is made (ADR 0009): "Regenerate" and a new country keep
 * them, another kind of computer frees them. Pure. */

import type { FingerprintRequest, GeneratedFingerprint } from "@/shared/api/types";
import { toggleLock } from "../editor/paths";
import { constraintsOf, withLocked } from "../editor/regenerate";

/** The fields the preview lets a user fix. */
export const FIXABLE = {
  cpu: "device.cpu.cores",
  memory: "device.memory_gb",
  gpu: "device.gpu",
  screen: "device.screens[0]",
} as const;

export interface Fixed {
  /** The computer the values belong to. */
  scope: string;
  locks: string[];
  /** The fingerprint the values are taken from (null: nothing was fixed yet). */
  source: GeneratedFingerprint | null;
}

export const NOTHING_FIXED: Fixed = { scope: "", locks: [], source: null };

/** What makes two requests ask for the same computer: fixed values pass from one to the other. */
export function scopeOf({ os, class: kind, like_host }: FingerprintRequest): string {
  return JSON.stringify([os ?? null, kind ?? null, like_host ?? false]);
}

/** `fixed` as it counts for `request` (nothing, when it belongs to another computer). */
export function fixedFor(fixed: Fixed, request: FingerprintRequest): Fixed {
  return fixed.scope === scopeOf(request) ? fixed : NOTHING_FIXED;
}

/** `fixed` with the value at `path` of the shown fingerprint fixed, or freed. */
export function toggled(fixed: Fixed, request: FingerprintRequest, shown: GeneratedFingerprint, path: string): Fixed {
  return { scope: scopeOf(request), locks: toggleLock(fixedFor(fixed, request).locks, path), source: shown };
}

/** The request with the fixed values the generator can be asked for. */
export function requestWith(request: FingerprintRequest, { locks, source }: Fixed): FingerprintRequest {
  return source && locks.length > 0 ? { ...request, constraints: constraintsOf(source.device, locks) } : request;
}

/** The new fingerprint with the fixed values put back; the same object when nothing had to be. */
export function resultWith(generated: GeneratedFingerprint, { locks, source }: Fixed): GeneratedFingerprint {
  if (!source || locks.length === 0) return generated;
  const kept = withLocked(source, generated, locks);
  return JSON.stringify(kept.device) === JSON.stringify(generated.device) ? generated : { ...generated, device: kept.device };
}
