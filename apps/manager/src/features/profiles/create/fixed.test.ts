import { describe, expect, it } from "vitest";
import type { GeneratedFingerprint } from "@/shared/api/types";
import { FIXABLE, fixedFor, NOTHING_FIXED, requestWith, resultWith, toggled } from "./fixed";

function fingerprint(cores: number, memory: number, set: string): GeneratedFingerprint {
  return {
    device: {
      os: { name: "windows", version: "11", build: "26100", arch: "x86_64" }, browser: { brand: "chrome", version: "engine" },
      cpu: { cores }, memory_gb: memory, gpu: { set },
      screens: [{ width: 1920, height: 1080, dpr: 1, refresh_hz: 60, internal: false }], battery: "none",
    },
    noise: { seed: "s" }, report: { score: 100, findings: [] },
  } as unknown as GeneratedFingerprint;
}

const WINDOWS = { os: "windows" as const };
const SHOWN = fingerprint(8, 16, "nvidia-geforce-gtx-1660-d3d11-win11");

describe("values fixed before the profile is made", () => {
  it("ask the generator for what it can be asked for", () => {
    const fixed = toggled(toggled(NOTHING_FIXED, WINDOWS, SHOWN, FIXABLE.cpu), WINDOWS, SHOWN, FIXABLE.gpu);
    expect(requestWith(WINDOWS, fixed)).toEqual({ os: "windows", constraints: { cores: 8, gpu_vendor: "nvidia" } });
    expect(requestWith(WINDOWS, NOTHING_FIXED)).toBe(WINDOWS);
  });

  it("stay as they were in the next fingerprint, the rest is new", () => {
    const fixed = toggled(NOTHING_FIXED, WINDOWS, SHOWN, FIXABLE.gpu);
    const next = resultWith(fingerprint(4, 8, "nvidia-geforce-rtx-3060-d3d11-win11"), fixed);
    expect(next.device.gpu.set).toBe("nvidia-geforce-gtx-1660-d3d11-win11");
    expect(next.device.cpu.cores).toBe(4);
    const same = fingerprint(4, 8, "nvidia-geforce-gtx-1660-d3d11-win11");
    expect(resultWith(same, fixed)).toBe(same);
  });

  it("are freed one by one, and all by another kind of computer", () => {
    const fixed = toggled(NOTHING_FIXED, WINDOWS, SHOWN, FIXABLE.cpu);
    expect(toggled(fixed, WINDOWS, SHOWN, FIXABLE.cpu).locks).toEqual([]);
    expect(fixedFor(fixed, { ...WINDOWS, country: "DE" }).locks).toEqual([FIXABLE.cpu]);
    expect(fixedFor(fixed, { ...WINDOWS, class: "laptop" })).toBe(NOTHING_FIXED);
  });
});
