import { describe, expect, it } from "vitest";
import { flag, relativeTime } from "./format";

describe("format", () => {
  it("says how long ago", () => {
    const now = Date.parse("2026-12-16T12:00:00Z");
    expect(relativeTime("2026-12-16T11:55:00Z", "en", now)).toBe("5 minutes ago");
    expect(relativeTime("2026-12-15T12:00:00Z", "en", now)).toBe("yesterday");
    expect(relativeTime("not a time", "en", now)).toBeNull();
  });

  it("turns a country code into its flag", () => {
    expect(flag("de")).toBe("🇩🇪");
    expect(flag("EU1")).toBe("");
  });
});
