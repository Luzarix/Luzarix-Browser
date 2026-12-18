import { describe, expect, it } from "vitest";
import type { ProxyCheck, ValidationReport } from "@/shared/api/types";
import { verdictOf } from "./verdict";

const report = (...levels: ("error" | "warning" | "info")[]): ValidationReport => ({
  score: 90,
  findings: levels.map((level) => ({ level, rule: "r", message_key: "k", field: "device" })),
});

const checked = (ok: boolean): ProxyCheck => ({ ok, checked_at: "2026-12-18T10:00:00Z" });

describe("the check verdict", () => {
  it("is a problem on a validator error or a failed proxy", () => {
    expect(verdictOf(report("error"), false, undefined)).toBe("problems");
    expect(verdictOf(report(), true, checked(false))).toBe("problems");
  });

  it("warns on a validator warning or a proxy never checked, else is ready", () => {
    expect(verdictOf(report("warning", "info"), true, checked(true))).toBe("warnings");
    expect(verdictOf(report(), true, undefined)).toBe("warnings");
    expect(verdictOf(report("info"), false, undefined)).toBe("ready");
  });
});
