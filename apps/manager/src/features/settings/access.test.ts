import { describe, expect, it } from "vitest";
import { isComplete, parseOrigins, reachOf, withReach } from "./access";

const OFF = { enabled: false, all_interfaces: false };

describe("remote access", () => {
  it("reaches this computer, one address or all of them", () => {
    expect(reachOf(OFF)).toBe("computer");
    const one = { ...withReach(OFF, "address"), address: "192.0.2.7" };
    expect(reachOf(one)).toBe("address");
    const all = withReach(one, "all");
    expect(reachOf(all)).toBe("all");
    expect(all.address).toBeUndefined();
    expect(reachOf(withReach(all, "computer"))).toBe("computer");
  });

  it("is not saved without the address it asks for", () => {
    const asked = withReach({ ...OFF, enabled: true }, "address");
    expect(isComplete(asked)).toBe(false);
    expect(isComplete({ ...asked, address: "192.0.2.7" })).toBe(true);
    expect(isComplete({ ...asked, enabled: false })).toBe(true);
    expect(isComplete({ ...OFF, enabled: true })).toBe(true);
  });

  it("takes origins from what is typed", () => {
    const text = "https://Panel.example/login\nhttp://localhost:5173, panel.example https://panel.example";
    expect(parseOrigins(text)).toEqual(["https://panel.example", "http://localhost:5173"]);
    expect(parseOrigins("  ")).toEqual([]);
  });
});
