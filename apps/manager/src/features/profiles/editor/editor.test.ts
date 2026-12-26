import { describe, expect, it } from "vitest";
import type { FingerprintRequest, GeneratedFingerprint, Profile } from "@/shared/api/types";
import { exportName, formatOf, kindsOf } from "./cookie-text";
import { GROUPS } from "./fields";
import { coordinatesOf, coordinatesText, startingPoint } from "./geo";
import { keyboardNames } from "./keyboards";
import { covers, findingsAt, getAt, isLocked, setAt, steps, toggleLock } from "./paths";
import { generateOfAnyKind, gpuVendor, locksAfter, regenerateRequest, withLocked } from "./regenerate";
import { tagsFrom } from "@/shared/lib/tags";
import { changedSections, metaOf, needsStop, rebased } from "./sections";

function profile(): Profile {
  return {
    id: "p", name: "Shop", revision: 3,
    device: {
      os: { name: "windows", version: "11", build: "26100", arch: "x86_64" },
      browser: { brand: "chrome", version: "engine" },
      cpu: { cores: 8 }, memory_gb: 16, gpu: { set: "nvidia-geforce-gtx-1660-d3d11-win11" },
      screens: [{ width: 1920, height: 1080, dpr: 1, refresh_hz: 60, internal: false }],
      battery: "none", storage_gb: 512, fonts: { set: "win11-en" }, voices: { set: "win11-en" },
    },
    locale: { languages: "auto", timezone: "auto", geolocation: "auto" },
    network: { webrtc: "auto", quic: "auto" },
    noise: { seed: "AAAA" },
    behavior: {}, start: { window_mode: "offscreen", restore_session: true }, automation: { cdp: false },
  };
}

function generated(os: "windows" | "macos" = "windows"): GeneratedFingerprint {
  const base = profile();
  return {
    device: { ...base.device, os: { ...base.device.os, name: os }, cpu: { cores: 4 }, memory_gb: 8,
      screens: [{ width: 1366, height: 768, dpr: 1, refresh_hz: 60, internal: false }] },
    noise: { seed: "BBBB" },
    report: { score: 100, findings: [] },
  };
}

describe("field paths", () => {
  it("read and write fields of a copy, list indices included", () => {
    expect(steps("device.screens[0].dpr")).toEqual(["device", "screens", 0, "dpr"]);
    const before = profile();
    const after = setAt(before, "device.screens[0].width", 1600);
    expect(getAt(after, "device.screens[0].width")).toBe(1600);
    expect(getAt(before, "device.screens[0].width")).toBe(1920);
    expect(after.device.cpu).toBe(before.device.cpu);
    expect(getAt(before, "device.nothing.here")).toBeUndefined();
  });

  it("fix a field and everything under it", () => {
    expect(covers("device.screens[0]", "device.screens[0].dpr")).toBe(true);
    expect(covers("device.cpu", "device.cpu_count")).toBe(false);
    const locks = toggleLock(["device.screens[0].width"], "device.screens[0]");
    expect(locks).toEqual(["device.screens[0]"]);
    expect(isLocked(locks, "device.screens[0].height")).toBe(true);
    expect(toggleLock(locks, "device.screens[0].height")).toEqual([]);
  });

  it("find the findings of a field and of the fields under it", () => {
    const finding = { rule: "r", level: "warning" as const, message_key: "k", field: "device.screens[0].dpr" };
    expect(findingsAt([finding], "device.screens[0]")).toHaveLength(1);
    expect(findingsAt([finding], "device.cpu.cores")).toHaveLength(0);
  });

  it("every field of the tab names a field of the profile", () => {
    for (const field of GROUPS.flatMap((group) => group.fields)) expect(() => steps(field.path), field.path).not.toThrow();
  });
});

describe("regenerate", () => {
  it("asks for the fixed values the generator takes", () => {
    const request = regenerateRequest(profile(), ["device.cpu.cores", "device.gpu", "device.screens[0]"]);
    expect(request.constraints).toEqual({ cores: 8, gpu_vendor: "nvidia", screen: { width: 1920, height: 1080 } });
    expect(request).toMatchObject({ os: "windows", class: "desktop" });
    expect(gpuVendor("intel-uhd-630-d3d11-win10")).toBe("intel");
    expect(gpuVendor("this-computer/amd-radeon-tm-graphics-0fd38a11")).toBe("amd");
    expect(gpuVendor("unknown-card")).toBeUndefined();
  });

  it("takes another kind of computer only where the profile's is not possible here", async () => {
    const asked: FingerprintRequest[] = [];
    const answers = (problem: string) => async (request: FingerprintRequest) => {
      asked.push(request);
      if (request.class === "laptop") throw { kind: problem, message: "no" };
      return generated();
    };
    const laptop = { os: "windows", class: "laptop" } as const;
    await generateOfAnyKind(laptop, answers("not_supported"));
    expect(asked.map((request) => request.class)).toEqual(["laptop", undefined]);
    await expect(generateOfAnyKind(laptop, answers("unreachable"))).rejects.toMatchObject({ kind: "unreachable" });
    await expect(generateOfAnyKind({ os: "windows" }, async () => Promise.reject({ kind: "not_supported", message: "no" }))).rejects.toMatchObject({ kind: "not_supported" });
  });

  it("keeps every fixed field and takes the rest from the new model", () => {
    const next = withLocked(profile(), generated(), ["device.memory_gb", "noise.seed"]);
    expect(next.device.memory_gb).toBe(16);
    expect(next.device.cpu.cores).toBe(4);
    expect(next.noise.seed).toBe("AAAA");
  });

  it("keeps the driver's setting when it is fixed, its default included", () => {
    const forced = generated();
    forced.device.graphics_driver = { anisotropic_filtering: "x16" };
    const lock = ["device.graphics_driver"];
    expect(withLocked(profile(), forced, []).device.graphics_driver).toEqual({ anisotropic_filtering: "x16" });
    const kept = withLocked(profile(), forced, lock);
    expect(JSON.stringify(kept.device)).not.toContain("graphics_driver");
    const own = setAt(profile(), "device.graphics_driver", { anisotropic_filtering: "x8" });
    expect(withLocked(own, generated(), lock).device.graphics_driver).toEqual({ anisotropic_filtering: "x8" });
  });

  it("frees the model's fixed fields when the OS changes", () => {
    const locks = ["device.memory_gb", "locale.timezone"];
    const next = withLocked(profile(), generated("macos"), locks);
    expect(next.device.memory_gb).toBe(8);
    expect(locksAfter(profile(), generated("macos"), locks)).toEqual(["locale.timezone"]);
  });
});

describe("saving", () => {
  it("sends only the changed sections", () => {
    const before = profile();
    const after = { ...setAt(before, "start.window_mode", "visible"), locks: [] };
    const sections = changedSections(before, after);
    expect(Object.keys(sections)).toEqual(["start"]);
    expect(needsStop(sections)).toBe(false);
    const moved = changedSections(before, { ...setAt(before, "device.cpu.cores", 4), locks: ["device.cpu.cores"] });
    expect(Object.keys(moved).sort()).toEqual(["device", "locks"]);
    expect(needsStop(moved)).toBe(true);
  });

  it("goes on from a newer stored profile with what was edited, but its extensions", () => {
    const before = profile();
    const draft = { ...setAt(before, "start.window_mode", "visible"), name: "Shop 2" };
    const stored = { ...profile(), revision: 4, notes: "new", start: { ...before.start, extensions: ["a"] } };
    const next = rebased(before, draft, stored);
    expect(next).toEqual({ ...stored, name: "Shop 2", start: { ...stored.start, window_mode: "visible" } });
    expect(changedSections(stored, rebased(before, before, stored))).toEqual({});
  });
});

describe("the graphics driver", () => {
  it("is left out of the profile for the default and never saved empty", () => {
    const own = setAt(profile(), "device.graphics_driver", { anisotropic_filtering: "x8" });
    expect(changedSections(profile(), own).device?.graphics_driver).toEqual({ anisotropic_filtering: "x8" });
    expect(changedSections(profile(), setAt(own, "device.graphics_driver", undefined))).toEqual({});
  });
});

describe("profile details", () => {
  it("are saved whole when any of them changed, an empty folder meaning the root", () => {
    const before = { ...profile(), folder: "EU", tags: ["shop"], notes: "" };
    expect(changedSections(before, { ...before, notes: undefined, folder: " EU " })).toEqual({});
    const sections = changedSections(before, { ...before, name: " Shop 2 ", folder: "", color: "teal" });
    expect(sections.meta).toEqual({ name: "Shop 2", tags: ["shop"], labels: {}, color: "teal", notes: "" });
    expect(needsStop(sections)).toBe(false);
    expect(metaOf(before).folder).toBe("EU");
  });

  it("read tags from comma-separated text without empty and repeated ones", () => {
    expect(tagsFrom(" eu, shop ,, eu,new one ")).toEqual(["eu", "shop", "new one"]);
  });
});

describe("cookie text", () => {
  it("is JSON when it starts as JSON does, else Netscape", () => {
    expect(formatOf('  [{"name": "a"}]')).toBe("json");
    expect(formatOf("{\"cookies\": []}")).toBe("json");
    expect(formatOf("# Netscape HTTP Cookie File")).toBe("netscape");
  });

  it("goes to files named after the profile and the day, and clears kinds by group", () => {
    expect(exportName("Shop", "netscape", new Date("2026-12-18T10:00:00Z"))).toBe("Shop cookies 2026-12-18.txt");
    expect(kindsOf(["cookies", "cache"])).toEqual(["cookies", "http_cache"]);
  });
});

describe("fixed geolocation", () => {
  it("reads latitude, longitude and an optional accuracy within the limits", () => {
    expect(coordinatesOf("55.7558, 37.6173")).toEqual({ latitude: 55.7558, longitude: 37.6173, accuracy_m: 50 });
    expect(coordinatesOf("-33.9 18.4 20")).toEqual({ latitude: -33.9, longitude: 18.4, accuracy_m: 20 });
    expect(coordinatesOf("91, 10")).toBeUndefined();
    expect(coordinatesOf("10")).toBeUndefined();
    expect(coordinatesOf("10, x")).toBeUndefined();
    expect(coordinatesText({ latitude: 1.5, longitude: 2, accuracy_m: 50 })).toBe("1.5, 2, 50");
  });

  it("starts from the resolved position when there is one", () => {
    const place = { latitude: 52.52, longitude: 13.4, accuracy_m: 300 };
    expect(startingPoint(place)).toBe(place);
    expect(startingPoint(undefined)).toEqual({ latitude: 0, longitude: 0, accuracy_m: 50 });
  });
});

describe("keyboards", () => {
  it("go by name, a variant with its own word", () => {
    const names = keyboardNames(["en-US-dvorak", "ru-RU", "de-AT", "en-US"], "en");
    expect(names.map(([tag]) => tag)).toEqual(["en-US", "en-US-dvorak", "de-AT", "ru-RU"]);
    expect(names[1][1]).toBe("English (United States), dvorak");
  });
});
