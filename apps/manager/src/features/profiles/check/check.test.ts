import { describe, expect, it } from "vitest";
import type { LeakReport, LeakVerdict, ProxyCheck, ValidationReport } from "@/shared/api/types";
import { verdictOf } from "./verdict";

const report = (...levels: ("error" | "warning" | "info")[]): ValidationReport => ({
  score: 90,
  findings: levels.map((level) => ({ level, rule: "r", message_key: "k", field: "device" })),
});

const checked = (ok: boolean): ProxyCheck => ({ ok, checked_at: "2026-12-18T10:00:00Z" });

const leaks = (verdict: LeakVerdict): LeakReport => ({
  checked_at: "2026-12-18T10:00:00Z",
  exit_ips: [],
  findings: [{ check: "webrtc", verdict }],
});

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

  it("takes a leak for a problem and another WebRTC address for a warning", () => {
    expect(verdictOf(report(), false, undefined, leaks("leak"))).toBe("problems");
    expect(verdictOf(report(), false, undefined, leaks("differs"))).toBe("warnings");
    expect(verdictOf(report(), false, undefined, leaks("unknown"))).toBe("ready");
  });
});
