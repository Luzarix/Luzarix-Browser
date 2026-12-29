/** "Regenerate" with fixed fields (ADR 0009): `fingerprint.generate` gets what its constraints can carry, and every
 * fixed field of the model and the seed is put back into the new one before it is shown and validated. */

import type { fingerprintApi } from "@/shared/api/fingerprint";
import { asCommandError } from "@/shared/api/invoke";
import type { DeviceModel, FingerprintRequest, GeneratedFingerprint, OsName, Profile } from "@/shared/api/types";
import { gpuId } from "../create/describe";
import { mayBeAbsent } from "./fields";
import { getAt, isLocked, setAt } from "./paths";

const VENDORS = ["nvidia", "amd", "intel", "apple"];

/** The vendor of a catalogue GPU set (`nvidia-geforce-gtx-1660-d3d11-win11` → `nvidia`). */
export function gpuVendor(set: string): string | undefined {
  const first = gpuId(set).split("-")[0];
  return VENDORS.includes(first) ? first : undefined;
}

type Constraints = NonNullable<FingerprintRequest["constraints"]>;

/** The fixed values of `device` the generator takes. */
export function constraintsOf(device: DeviceModel, locks: readonly string[]): Constraints {
  const screen = device.screens[0];
  const constraints: Constraints = {};
  if (isLocked(locks, "device.cpu.cores")) constraints.cores = device.cpu.cores;
  if (isLocked(locks, "device.memory_gb")) constraints.memory_gb = device.memory_gb;
  if (screen && (isLocked(locks, "device.screens[0].width") || isLocked(locks, "device.screens[0].height"))) {
    constraints.screen = { width: screen.width, height: screen.height };
  }
  const vendor = isLocked(locks, "device.gpu") ? gpuVendor(device.gpu.set) : undefined;
  if (vendor) constraints.gpu_vendor = vendor;
  return constraints;
}

/** A model for `request`. Where this computer cannot be of the profile's kind (a laptop with few processors was never
 * sold with some graphics cards), one of the kind it can be. */
export async function generateOfAnyKind(request: FingerprintRequest, generate: typeof fingerprintApi.generate): Promise<GeneratedFingerprint> {
  try {
    return await generate(request);
  } catch (thrown) {
    if (!request.class || asCommandError(thrown).kind !== "not_supported") throw thrown;
    return generate({ ...request, class: undefined });
  }
}

/** What to ask for: the profile's OS (or `os`), its kind of computer, and the fixed values the generator takes. */
export function regenerateRequest(profile: Profile, locks: readonly string[], os?: OsName, country?: string): FingerprintRequest {
  const { device } = profile;
  const kind = device.battery === "none" ? "desktop" : "laptop";
  const { proxy, tor } = profile.network;
  return { os: os ?? device.os.name, country, class: kind, proxy, tor: tor && true, constraints: constraintsOf(device, locks) };
}

/** The profile with the new model and seed, every fixed field of either kept as it was. A new OS frees the model's
 * fixed fields (they belong to the other OS). */
export function withLocked<T extends Pick<Profile, "device" | "noise">>(profile: T, generated: GeneratedFingerprint, locks: readonly string[]): T {
  let next: T = { ...profile, device: generated.device, noise: generated.noise };
  const sameOs = generated.device.os.name === profile.device.os.name;
  for (const lock of locks) {
    const kept = lock.startsWith("noise") || (sameOs && lock.startsWith("device"));
    const value = getAt(profile, lock);
    if (kept && (value !== undefined || mayBeAbsent(lock))) next = setAt(next, lock, value);
  }
  return next;
}

/** Fixed paths that still apply after a regeneration (a new OS drops those of the model). */
export function locksAfter(profile: Profile, generated: GeneratedFingerprint, locks: readonly string[]): string[] {
  if (generated.device.os.name === profile.device.os.name) return [...locks];
  return locks.filter((lock) => !lock.startsWith("device"));
}
