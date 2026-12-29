import { describe, expect, it } from "vitest";
import type { DeviceModel, ProxyInfo } from "@/shared/api/types";
import { buildDraft, emptyForm, fingerprintRequest, kindChoices, problem, proxyOf, withSavedProxy, withTorCountry } from "./form";
import { NOTHING_MADE } from "./making";

const MODEL = { cpu: { cores: 4 } } as unknown as DeviceModel;
const MADE = { ...NOTHING_MADE, device: MODEL };

describe("new-profile form", () => {
  it("asks the service only for what the user chose", () => {
    const untouched = emptyForm("Shop", "");
    expect(fingerprintRequest(untouched)).toEqual({ os: undefined, class: undefined, country: undefined, like_host: false, proxy: undefined });
    expect(fingerprintRequest({ ...untouched, os: "windows", kind: "laptop", country: "DE", likeHost: true })).toEqual({
      os: "windows", class: "laptop", country: "DE", like_host: true, proxy: undefined,
    });
  });

  it("tells the generator which profiles share the address", () => {
    const form = emptyForm("Shop", "");
    expect(proxyOf({ ...form, savedProxy: "p1" })).toBeUndefined();
    expect(proxyOf({ ...form, routeSource: "saved", savedProxy: "p1" })).toBe("p1");
    expect(proxyOf({ ...form, routeSource: "new" })).toMatch(/^0{8}-/);
  });

  it("offers the kinds of computers this one can be, every one while that is not known", () => {
    expect(kindChoices([])).toEqual(["auto", "desktop", "laptop"]);
    expect(kindChoices(["desktop"])).toEqual(["auto", "desktop"]);
  });

  it("makes one profile with the model the user looked at and what was set by hand", () => {
    const form = { ...emptyForm("Shop", "EU"), tags: "eu, shop", color: "teal" as const, routeSource: "new" as const, proxy: "10.0.0.1:1080:u:p", protocol: "socks5" as const };
    const made = { ...MADE, locks: ["device.gpu"], network: { webrtc: "disabled", quic: "auto" }, locale: { ...MADE.locale, timezone: "Europe/Berlin" } };
    const draft = buildDraft(form, ["Shop"], made);
    expect(draft).toMatchObject({ names: ["Shop 1"], folder: "EU", tags: ["eu", "shop"], color: "teal", device: MODEL, locks: ["device.gpu"] });
    expect(draft.proxies).toEqual(["socks5://u:p@10.0.0.1:1080"]);
    expect(draft.network).toEqual({ webrtc: "disabled", quic: "auto" });
    expect(draft.locale?.timezone).toBe("Europe/Berlin");
  });

  it("makes many profiles, each with its own generated model and the proxies in turn", () => {
    const form = { ...emptyForm("Ads", ""), mode: "bulk" as const, count: 3, routeSource: "new" as const, proxies: "10.0.0.1:80\nbad\n10.0.0.2:80" };
    const draft = buildDraft(form, [], MADE);
    expect(draft.names).toEqual(["Ads 1", "Ads 2", "Ads 3"]);
    expect(draft.device).toBeUndefined();
    expect(draft.locks).toBeUndefined();
    expect(draft.proxies).toEqual(["http://10.0.0.1:80", "http://10.0.0.2:80"]);
  });

  it("takes a proxy of the list, and none of the lines left in the other choice", () => {
    const form = { ...emptyForm("Shop", ""), routeSource: "saved" as const, savedProxy: "p1", proxy: "10.0.0.1:1080" };
    expect(buildDraft(form, [], MADE)).toMatchObject({ network: { proxy: "p1" }, proxies: [] });
    expect(buildDraft({ ...form, routeSource: "none" }, [], MADE).network?.proxy).toBeUndefined();
  });

  it("goes through Tor with the country of its exit, and shares its address with nobody", () => {
    const form = { ...emptyForm("Shop", ""), routeSource: "tor" as const, savedProxy: "p1" };
    const chosen = { ...form, ...withTorCountry(form, { country: "DE" }) };
    expect(chosen).toMatchObject({ tor: { country: "DE" }, country: "DE" });
    expect(withTorCountry(chosen, {})).toEqual({ tor: {}, country: "" });
    expect(withTorCountry({ ...chosen, country: "US" }, { country: "FR" })).toEqual({ tor: { country: "FR" } });
    expect(fingerprintRequest(chosen)).toMatchObject({ tor: true, proxy: undefined });
    expect(buildDraft(chosen, [], { ...MADE, network: { webrtc: "direct", quic: "auto" } })).toMatchObject({ network: { tor: { country: "DE" }, webrtc: "auto" }, proxies: [] });
    expect(problem(chosen, true)).toBeNull();
  });

  it("lets the country follow the proxy until the user chooses one", () => {
    const seen = (id: string, country: string) => ({ id, last_check: { ok: true, exit: { country } } }) as unknown as ProxyInfo;
    const proxies = [seen("p1", "DE"), seen("p2", "FR"), { id: "p3" } as ProxyInfo];
    const form = emptyForm("A", "");
    const first = { ...form, ...withSavedProxy(form, proxies, "p1") };
    expect(first).toMatchObject({ savedProxy: "p1", country: "DE" });
    expect(withSavedProxy(first, proxies, "p2")).toEqual({ savedProxy: "p2", country: "FR" });
    expect(withSavedProxy(first, proxies, "p3")).toEqual({ savedProxy: "p3", country: "" });
    expect(withSavedProxy({ ...first, country: "US" }, proxies, "p2")).toEqual({ savedProxy: "p2" });
  });

  it("says what is missing", () => {
    const form = emptyForm("A", "");
    expect(problem({ ...form, name: " " }, true)).toBe("create.name");
    expect(problem(form, false)).toBe("preview.need");
    expect(problem(form, true)).toBeNull();
    expect(problem({ ...form, routeSource: "new", proxy: "nonsense" }, true)).toBe("create.proxy_invalid");
    expect(problem({ ...form, routeSource: "new" }, true)).toBe("create.proxy_pick");
    expect(problem({ ...form, routeSource: "saved" }, true)).toBe("create.proxy_pick");
    expect(problem({ ...form, mode: "bulk", count: 0 }, false)).toBe("create.count");
    expect(problem({ ...form, mode: "bulk" }, false)).toBeNull();
  });
});
