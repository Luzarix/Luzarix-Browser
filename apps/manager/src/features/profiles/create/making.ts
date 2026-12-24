/** A profile before it exists: the model the generator gave with what the user changed in it, and its other settings.
 * "Regenerate" and a new country keep the values set by hand, another kind of computer frees them (ADR 0009). Pure. */

import type { DeviceModel, FingerprintRequest, GeneratedFingerprint } from "@/shared/api/types";
import { constraintsOf, withLocked } from "../editor/regenerate";
import type { EditedSections } from "../editor/use-editor";

/** The fields the summary of the fingerprint lets a user fix as they are. */
export const FIXABLE = {
  cpu: "device.cpu.cores",
  memory: "device.memory_gb",
  gpu: "device.gpu",
  screen: "device.screens[0]",
} as const;

export interface Making extends EditedSections {
  /** The kind of computer the model belongs to. */
  scope: string;
  locks: string[];
  device?: DeviceModel;
  noise?: GeneratedFingerprint["noise"];
}

/** The settings the service gives a new profile (`profiles.create`). */
export const SERVICE_DEFAULTS = {
  locale: { languages: "auto", timezone: "auto", geolocation: "auto" },
  network: { webrtc: "auto", quic: "auto" },
  start: { window_mode: "offscreen", restore_session: true },
  behavior: { input: "natural" },
  automation: { cdp: false },
} as const satisfies Omit<EditedSections, "device" | "locks">;

export const NOTHING_MADE: Making = { ...SERVICE_DEFAULTS, scope: "", locks: [] };

/** What makes two requests ask for the same computer: values set by hand pass from one to the other. */
export function scopeOf({ os, class: kind, like_host }: FingerprintRequest): string {
  return JSON.stringify([os ?? null, kind ?? null, like_host ?? false]);
}

/** The fixed paths that still count for `request`: those of the model belong to its kind of computer. */
function locksFor(making: Making, request: FingerprintRequest): string[] {
  return making.scope === scopeOf(request) ? making.locks : making.locks.filter((lock) => !lock.startsWith("device"));
}

/** The request with the fixed values the generator can be asked for. */
export function asked(making: Making, request: FingerprintRequest): FingerprintRequest {
  const locks = locksFor(making, request).filter((lock) => lock.startsWith("device"));
  return making.device && locks.length > 0 ? { ...request, constraints: constraintsOf(making.device, locks) } : request;
}

/** The profile with the generated model in it, every value set by hand put back. */
export function answered(making: Making, request: FingerprintRequest, generated: GeneratedFingerprint): Making {
  const { device, noise } = making;
  const next = { ...making, scope: scopeOf(request), locks: locksFor(making, request) };
  if (!device || !noise) return { ...next, device: generated.device, noise: generated.noise };
  return withLocked({ ...next, device, noise }, generated, next.locks);
}
