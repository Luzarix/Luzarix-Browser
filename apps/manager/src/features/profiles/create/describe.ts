/** Words for a device model: the graphics card's name from its catalogue set, the countries to choose from. */

/** Tokens of a GPU set id that name the API or the OS, not the card (`d3d11`, `win11`, `metal`). */
const API_OR_OS = /^(d3d\d+|win\d+|windows|metal|macos\d*|vulkan|gl|gles|angle|opengl)$/;
const UPPER = new Set(["nvidia", "amd", "gtx", "rtx", "rx", "uhd", "hd", "xt", "ti", "gt", "mx", "super"]);
const PROPER: Record<string, string> = { intel: "Intel", apple: "Apple", radeon: "Radeon", geforce: "GeForce", iris: "Iris", arc: "Arc", with: "with" };
/** A set the service read on a computer: `this-computer/<card>-<eight digits of its values>`. */
const READ_HERE = /^this-computer\/(.+)-[0-9a-f]{8}$/;
/** What is left of `(R)` and `(TM)` in a name. */
const MARKS = new Set(["r", "tm"]);

/** The card's part of a set's id. */
export function gpuId(set: string): string {
  return READ_HERE.exec(set)?.[1] ?? set;
}

/** The device number after a card's model (`1f82` in `gtx-1650-1f82`): several cards share one name. */
const DEVICE_NUMBER = /^[0-9a-f]{4}$/;

/** `nvidia-geforce-gtx-1660-d3d11-win11` → `NVIDIA GeForce GTX 1660`. */
export function gpuName(set: string): string {
  const tokens = gpuId(set).split("-").filter((token) => !API_OR_OS.test(token) && !MARKS.has(token));
  const last = tokens.length - 1;
  const model = tokens.findIndex((token) => /\d/.test(token));
  return tokens
    .filter((token, index) => index !== last || model === last || !DEVICE_NUMBER.test(token))
    .map((token) => (UPPER.has(token) ? token.toUpperCase() : (PROPER[token] ?? token.charAt(0).toUpperCase() + token.slice(1))))
    .join(" ")
    .replace("Max Q", "Max-Q");
}

/** Countries offered for a device model (two-letter codes); the window shows their names in its language. */
export const COUNTRIES = [
  "US", "GB", "CA", "AU", "DE", "FR", "IT", "ES", "NL", "BE", "CH", "AT", "PL", "CZ", "SE", "NO", "FI", "DK", "PT", "IE",
  "RO", "UA", "KZ", "BY", "RU", "TR", "IL", "AE", "IN", "JP", "KR", "SG", "HK", "TH", "VN", "ID", "PH", "BR", "MX", "AR",
  "CL", "CO", "ZA", "NZ",
];

/** Countries ordered by their name in `language`. */
export function countryOptions(language: string): { code: string; name: string }[] {
  const names = new Intl.DisplayNames([language], { type: "region" });
  const collator = new Intl.Collator(language);
  return COUNTRIES.map((code) => ({ code, name: names.of(code) ?? code })).sort((a, b) => collator.compare(a.name, b.name));
}

/** A short form of a profile's seed for the eye (the first characters). */
export function shortSeed(seed: string): string {
  return seed.replace(/[^A-Za-z0-9]/g, "").slice(0, 10);
}
