import { describe, expect, it } from "vitest";
import { torAfter } from "@/shared/lib/use-tor";
import { rerouted, wayOf, webrtcModes } from "./route";

describe("the way of a profile to the internet", () => {
  it("is one of three", () => {
    expect(wayOf({})).toBe("direct");
    expect(wayOf({ proxy: "p1" })).toBe("proxy");
    expect(wayOf({ tor: {} })).toBe("tor");
  });

  it("offers plain WebRTC only without a proxy, and no UDP with Tor", () => {
    expect(webrtcModes({})).toContain("direct");
    expect(webrtcModes({ proxy: "p1" })).toEqual(["auto", "proxy_udp", "tcp_only", "disabled"]);
    expect(webrtcModes({ tor: {} })).toEqual(["auto", "tcp_only", "disabled"]);
  });

  it("changes alone, except for a WebRTC mode that does not go with it", () => {
    const direct = { webrtc: "direct", quic: "disabled", blocking: { images: true } };
    const tor = rerouted(direct, { tor: { country: "DE" } });
    expect(tor).toEqual({ webrtc: "auto", quic: "disabled", blocking: { images: true }, tor: { country: "DE" } });
    expect(rerouted(tor, { proxy: "p1" })).toEqual({ webrtc: "auto", quic: "disabled", blocking: { images: true }, proxy: "p1" });
    expect(rerouted({ ...tor, webrtc: "disabled" }, {})).toEqual({ webrtc: "disabled", quic: "disabled", blocking: { images: true } });
  });
});

describe("the connection to Tor", () => {
  it("is what the last event says", () => {
    const connecting = { method: "tor.state", params: { stage: "connecting", percent: 40 } };
    const ready = { method: "tor.state", params: { stage: "ready", percent: 100 } };
    expect(torAfter(null, [connecting, ready])).toEqual(ready.params);
    const known = { stage: "off" as const, percent: 0 };
    expect(torAfter(known, [{ method: "proxy.updated", params: {} }])).toBe(known);
  });
});
