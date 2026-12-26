import { expect, test } from "vitest";
import type { ProxyInfo } from "@/shared/api/types";
import { filterProxies, isListed, type StateChoice } from "./filter";

const checked = (ok: boolean) => ({ ok, system: ok ? ("windows" as const) : undefined, checked_at: "2026-12-24T10:00:00Z", exit: ok ? { ips: ["192.0.2.7"], country: "DE", city: "Berlin", udp: true } : undefined });
const PROXIES: ProxyInfo[] = [
  { id: "1", protocol: "socks5", host: "a.example", port: 1080, used_by: 0, username: "ann", tags: ["eu"], last_check: checked(true) },
  { id: "2", protocol: "http", host: "b.example", port: 8080, used_by: 0, name: "Office", last_check: checked(false) },
  { id: "3", protocol: "http", host: "c.example", port: 8080, used_by: 0 },
];
const found = (search: string, state: StateChoice = "all") => filterProxies(PROXIES, { search, state }).map((proxy) => proxy.id);

test("the search reads names, addresses, places, exits, their systems and tags", () => {
  expect([found(""), found("office"), found(" berlin "), found("192.0.2.7"), found("eu"), found("8080"), found("windows")])
    .toEqual([["1", "2", "3"], ["2"], ["1"], ["1"], ["1"], ["2", "3"], ["1"]]);
});

test("a proxy that was never checked neither works nor fails", () => {
  expect([found("", "working"), found("", "home"), found("", "failed")]).toEqual([["1"], ["1"], ["2"]]);
});

test("a proxy is listed by its type, address and user", () => {
  const address = { protocol: "socks5", host: "A.example ", port: "1080", user: "ann" };
  expect(isListed(PROXIES, address)).toBe(true);
  expect(isListed(PROXIES, { ...address, user: "bob" })).toBe(false);
  expect(isListed(PROXIES, { ...address, protocol: "http" })).toBe(false);
});
