import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import type { GeneratedFingerprint } from "@/shared/api/types";
import { toggleLock, withValue } from "../editor/paths";
import { answered, asked, FIXABLE, NOTHING_MADE, SERVICE_DEFAULTS } from "./making";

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
const SHOWN = answered(NOTHING_MADE, WINDOWS, fingerprint(8, 16, "nvidia-geforce-gtx-1660-d3d11-win11"));
const NEXT = fingerprint(4, 8, "nvidia-geforce-rtx-3060-d3d11-win11");

describe("a profile being made", () => {
  it("asks the generator for the values that are fixed", () => {
    const fixed = { ...SHOWN, locks: toggleLock(toggleLock([], FIXABLE.cpu), FIXABLE.gpu) };
    expect(asked(fixed, WINDOWS)).toEqual({ os: "windows", constraints: { cores: 8, gpu_vendor: "nvidia" } });
    expect(asked(SHOWN, WINDOWS)).toBe(WINDOWS);
  });

  it("keeps a value set by hand in the next fingerprint, the rest is new", () => {
    const edited = withValue(SHOWN, "device.cpu.cores", 6);
    expect(edited.locks).toEqual(["device.cpu.cores"]);
    const next = answered(edited, { ...WINDOWS, country: "DE" }, NEXT);
    expect(next.device?.cpu.cores).toBe(6);
    expect(next.device?.gpu.set).toBe(NEXT.device.gpu.set);
  });

  it("takes a wholly new model for another kind of computer, the other settings stay", () => {
    const edited = withValue(withValue(SHOWN, "device.cpu.cores", 6), "network.webrtc", "disabled");
    const next = answered(edited, { ...WINDOWS, class: "laptop" }, NEXT);
    expect(next.device?.cpu.cores).toBe(4);
    expect(next.locks).toEqual([]);
    expect(next.network.webrtc).toBe("disabled");
  });

  it("begins with the settings the service gives a new profile", () => {
    const schema = JSON.parse(readFileSync(new URL("../../../../../../docs/reference/api.schema.json", import.meta.url), "utf8")) as
      { $defs: { ProfileCreateParams: { properties: Record<string, { default?: Record<string, unknown> }> } } };
    const { properties } = schema.$defs.ProfileCreateParams;
    for (const [section, value] of Object.entries(SERVICE_DEFAULTS)) expect(properties[section].default, section).toMatchObject(value);
  });
});
