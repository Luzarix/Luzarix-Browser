import { expect, test } from "vitest";
import type { ProxyCheck } from "@/shared/api/types";
import { looksLikeHome, telltales } from "./proxy-home";

const seen = (more: Partial<ProxyCheck> = {}, udp = true): ProxyCheck =>
  ({ ok: true, checked_at: "2026-12-26T10:00:00Z", system: "windows", exit: { ips: ["192.0.2.7"], country: "DE", udp }, ...more });

test("a Windows device with UDP and an address that stays looks like a home line", () => {
  expect(looksLikeHome(seen())).toBe(true);
  expect(telltales(seen())).toEqual([]);
});

test("another system, no UDP and an address that moves give a proxy away", () => {
  expect(telltales(seen({ system: "linux", exit_lasts_s: 300 }, false))).toEqual(["system", "udp", "moves"]);
  expect(telltales(seen({ system: "apple" }), "apple")).toEqual([]);
  expect(looksLikeHome(seen({ system: "linux" }))).toBe(false);
});

test("what no check has told is neither praised nor blamed", () => {
  expect(telltales(seen({ system: undefined }))).toEqual([]);
  expect(looksLikeHome(seen({ system: undefined }))).toBe(false);
  expect(looksLikeHome(undefined)).toBe(false);
  expect(looksLikeHome({ ok: false, checked_at: "2026-12-26T10:00:00Z" })).toBe(false);
});
