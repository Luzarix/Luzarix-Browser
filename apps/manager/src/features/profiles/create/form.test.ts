import { describe, expect, it } from "vitest";
import type { DeviceModel } from "@/shared/api/types";
import { buildDraft, emptyForm, fingerprintRequest, problem } from "./form";

const MODEL = { cpu: { cores: 4 } } as unknown as DeviceModel;

describe("new-profile form", () => {
  it("asks the service only for what the user chose", () => {
    expect(fingerprintRequest({ os: "host", kind: "auto", country: "", likeHost: false })).toEqual({
      os: undefined, class: undefined, country: undefined, like_host: false,
    });
    expect(fingerprintRequest({ os: "windows", kind: "laptop", country: "DE", likeHost: true })).toEqual({
      os: "windows", class: "laptop", country: "DE", like_host: true,
    });
  });

  it("makes one profile with the model the user looked at", () => {
    const form = { ...emptyForm("Shop", "EU"), tags: "eu, shop", proxy: "10.0.0.1:1080:u:p", protocol: "socks5" as const };
    const draft = buildDraft(form, ["Shop"], MODEL);
    expect(draft).toMatchObject({ names: ["Shop 1"], folder: "EU", tags: ["eu", "shop"], device: MODEL });
    expect(draft.proxies).toEqual(["socks5://u:p@10.0.0.1:1080"]);
    expect(buildDraft(form, [], MODEL, ["device.gpu"]).locks).toEqual(["device.gpu"]);
  });

  it("makes many profiles, each with its own generated model and the proxies in turn", () => {
    const form = { ...emptyForm("Ads", ""), mode: "bulk" as const, count: 3, proxies: "10.0.0.1:80\nbad\n10.0.0.2:80" };
    const draft = buildDraft(form, [], null);
    expect(draft.names).toEqual(["Ads 1", "Ads 2", "Ads 3"]);
    expect(draft.device).toBeUndefined();
    expect(draft.proxies).toEqual(["http://10.0.0.1:80", "http://10.0.0.2:80"]);
  });

  it("says what is missing", () => {
    expect(problem({ ...emptyForm(" ", "") }, MODEL)).toBe("create.name");
    expect(problem(emptyForm("A", ""), null)).toBe("preview.need");
    expect(problem({ ...emptyForm("A", ""), proxy: "nonsense" }, MODEL)).toBe("create.proxy_invalid");
    expect(problem({ ...emptyForm("A", ""), mode: "bulk", count: 0 }, null)).toBe("create.count");
    expect(problem({ ...emptyForm("A", ""), mode: "bulk" }, null)).toBeNull();
  });
});
