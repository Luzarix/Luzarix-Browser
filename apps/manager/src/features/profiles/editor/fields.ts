/** The Fingerprint tab's groups (plan §11.2 item 3): every field by its path in the profile, how it is edited, and
 * the limits of `lbp/1` (`docs/profile.md`). Labels are message keys `field.<id>`. */

export type FieldKind =
  | { kind: "number"; min: number; max: number }
  | { kind: "choice"; options: readonly (string | number)[] }
  | { kind: "switch" }
  | { kind: "catalog"; catalog: "gpu" | "fonts" | "voices" }
  | { kind: "text"; pattern: RegExp }
  | { kind: "auto_text"; pattern: RegExp; list?: "timezones" }
  | { kind: "languages" }
  | { kind: "geolocation" };

export type FieldDef = { id: string; path: string } & FieldKind;

export interface FieldGroup {
  id: string;
  fields: FieldDef[];
}

const num = (id: string, path: string, min: number, max: number): FieldDef => ({ id, path, kind: "number", min, max });
const choice = (id: string, path: string, options: readonly (string | number)[]): FieldDef => ({ id, path, kind: "choice", options });
const toggle = (id: string, path: string): FieldDef => ({ id, path, kind: "switch" });

const SCREEN = "device.screens[0]";

export const GROUPS: FieldGroup[] = [
  {
    id: "system",
    fields: [
      choice("os_name", "device.os.name", ["windows", "macos"]),
      { id: "os_version", path: "device.os.version", kind: "text", pattern: /^\d{1,2}(\.\d{1,2})?$/ },
      { id: "os_build", path: "device.os.build", kind: "text", pattern: /^\d{1,6}(\.\d{1,6}){0,3}$/ },
      choice("os_arch", "device.os.arch", ["x86_64", "arm64"]),
    ],
  },
  {
    id: "hardware",
    fields: [
      num("cores", "device.cpu.cores", 1, 256),
      choice("memory", "device.memory_gb", [2, 4, 8, 12, 16, 24, 32, 48, 64, 96, 128]),
      num("storage", "device.storage_gb", 16, 65536),
      num("touch_points", "device.touch_points", 0, 20),
    ],
  },
  {
    id: "screen",
    fields: [
      num("screen_width", `${SCREEN}.width`, 320, 16384),
      num("screen_height", `${SCREEN}.height`, 240, 16384),
      num("avail_width", `${SCREEN}.avail_width`, 320, 16384),
      num("avail_height", `${SCREEN}.avail_height`, 240, 16384),
      choice("dpr", `${SCREEN}.dpr`, [1, 1.25, 1.5, 1.75, 2, 2.25, 2.5, 3]),
      choice("refresh", `${SCREEN}.refresh_hz`, [60, 75, 90, 100, 120, 144, 165, 240]),
      choice("color_depth", `${SCREEN}.color_depth`, [24, 30]),
      choice("gamut", `${SCREEN}.gamut`, ["srgb", "p3", "rec2020"]),
    ],
  },
  { id: "graphics", fields: [{ id: "gpu", path: "device.gpu", kind: "catalog", catalog: "gpu" }] },
  {
    id: "media",
    fields: [
      choice("sample_rate", "device.audio.sample_rate", [44100, 48000, 96000]),
      num("cameras", "device.media_devices.cameras", 0, 8),
      num("microphones", "device.media_devices.microphones", 0, 8),
      num("speakers", "device.media_devices.speakers", 0, 8),
      choice("color_scheme", "device.theme.color_scheme", ["light", "dark"]),
    ],
  },
  {
    id: "fonts",
    fields: [
      { id: "fonts", path: "device.fonts", kind: "catalog", catalog: "fonts" },
      { id: "voices", path: "device.voices", kind: "catalog", catalog: "voices" },
      choice("keyboard", "device.keyboard", ["auto", "en-US", "ru-RU"]),
    ],
  },
  {
    id: "place",
    fields: [
      { id: "languages", path: "locale.languages", kind: "languages" },
      { id: "timezone", path: "locale.timezone", kind: "auto_text", pattern: /^[A-Za-z_]+(\/[A-Za-z0-9_+-]+)*$/, list: "timezones" },
      { id: "geolocation", path: "locale.geolocation", kind: "geolocation" },
    ],
  },
  {
    id: "noise",
    fields: [
      toggle("noise_canvas", "noise.canvas"),
      toggle("noise_webgl", "noise.webgl"),
      toggle("noise_audio", "noise.audio"),
      toggle("noise_rects", "noise.client_rects"),
    ],
  },
];

/** Fields of the model and the noise: they change only while the profile is stopped. */
export function needsStopped(path: string): boolean {
  return path.startsWith("device") || path.startsWith("noise");
}
