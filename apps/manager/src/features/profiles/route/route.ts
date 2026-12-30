/** The three ways of a profile to the internet, as the window offers them. Pure. */

import type { Profile, Route } from "@/shared/api/types";

export type Way = "direct" | "proxy" | "tor";

export function wayOf(route: Route): Way {
  if (route.tor) return "tor";
  return route.proxy === undefined ? "direct" : "proxy";
}

const WEBRTC = ["auto", "proxy_udp", "tcp_only", "disabled", "direct"];

/** The WebRTC modes that go with the way: plain WebRTC only with a direct one, UDP not with Tor. */
export function webrtcModes(route: Route): string[] {
  const way = wayOf(route);
  return WEBRTC.filter((mode) => (mode !== "direct" || way === "direct") && (mode !== "proxy_udp" || way !== "tor"));
}

/** The network settings with another route; a WebRTC mode that does not go with it becomes the usual one. */
export function rerouted(network: Profile["network"], route: Route): Profile["network"] {
  const next = { ...network, webrtc: webrtcModes(route).includes(network.webrtc) ? network.webrtc : "auto" };
  delete next.proxy;
  delete next.tor;
  if (route.tor) next.tor = route.tor;
  else if (route.proxy) next.proxy = route.proxy;
  return next;
}
