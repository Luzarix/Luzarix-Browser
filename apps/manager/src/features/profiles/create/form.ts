/** The new-profile form: its fields, the request of the fingerprint they describe, and the draft they make. Pure. */

import type { DeviceClass, Draft, FingerprintRequest, ProfileColor, ProxyInfo, Route, TorRoute } from "@/shared/api/types";
import { PROTOCOLS, proxyUrl, readProxyLines, type ProxyProtocol } from "@/shared/lib/proxy-lines";
import { tagsFrom } from "@/shared/lib/tags";
import { draftNames } from "../names";
import { rerouted } from "../route/route";
import { COUNTRIES } from "./describe";
import type { Making } from "./making";

export type Mode = "single" | "bulk";
export type OsChoice = "host" | "windows" | "macos";
export type KindChoice = "auto" | DeviceClass;
/** The way to the internet: directly, a proxy of the list, one (for many profiles: several) written here, or Tor. */
export type RouteSource = "none" | "saved" | "new" | "tor";

export interface Form {
  mode: Mode;
  name: string;
  folder: string;
  tags: string;
  color?: ProfileColor;
  notes: string;
  os: OsChoice;
  kind: KindChoice;
  /** Two-letter code; empty: chosen by the service. */
  country: string;
  likeHost: boolean;
  routeSource: RouteSource;
  /** The proxy of the list. */
  savedProxy: string;
  tor: TorRoute;
  /** One profile: its new proxy. */
  proxy: string;
  /** Many profiles: how many, and their new proxies, one per line. */
  count: number;
  proxies: string;
  /** For lines without a scheme. */
  protocol: ProxyProtocol;
}

export const MAX_COUNT = 1000;

export function emptyForm(name: string, folder: string): Form {
  return {
    mode: "single", name, folder, tags: "", notes: "", os: "host", kind: "auto", country: "", likeHost: false,
    routeSource: "none", savedProxy: "", tor: {}, proxy: "", count: 10, proxies: "", protocol: PROTOCOLS[0],
  };
}

/** The kinds of computers to choose from: those this computer can be; every one while that is not known. */
export function kindChoices(possible: readonly DeviceClass[]): KindChoice[] {
  const kinds: DeviceClass[] = ["desktop", "laptop"];
  return ["auto", ...kinds.filter((kind) => possible.length === 0 || possible.includes(kind))];
}

/** Stands for a proxy that is not in the list yet: no profile is behind it. */
const UNLISTED_PROXY = "00000000-0000-4000-8000-000000000000";

/** The proxy the models are made for: profiles behind one address get other numbers of processors. */
export function proxyOf(form: Pick<Form, "routeSource" | "savedProxy">): string | undefined {
  if (form.routeSource === "new") return UNLISTED_PROXY;
  return form.routeSource === "saved" && form.savedProxy ? form.savedProxy : undefined;
}

/** What the generated models must fit. */
export function fingerprintRequest(form: Pick<Form, "os" | "kind" | "country" | "likeHost" | "routeSource" | "savedProxy">): FingerprintRequest {
  return {
    os: form.os === "host" ? undefined : form.os,
    class: form.kind === "auto" ? undefined : form.kind,
    country: form.country || undefined,
    like_host: form.likeHost,
    proxy: proxyOf(form),
    tor: form.routeSource === "tor" || undefined,
  };
}

/** The country a proxy was last seen in, when a device can be made for it. */
function countryOf(proxies: readonly ProxyInfo[], id: string): string {
  const check = proxies.find((proxy) => proxy.id === id)?.last_check;
  const country = check?.ok ? (check.exit?.country ?? "") : "";
  return COUNTRIES.includes(country) ? country : "";
}

/** Choosing a proxy of the list: the country follows it, unless the user chose another one. */
export function withSavedProxy(form: Form, proxies: readonly ProxyInfo[], id: string): Partial<Form> {
  const follows = form.country === "" || form.country === countryOf(proxies, form.savedProxy);
  return follows ? { savedProxy: id, country: countryOf(proxies, id) } : { savedProxy: id };
}

/** Choosing the country Tor is left in: the device's country follows it, unless the user chose another one. */
export function withTorCountry(form: Form, tor: TorRoute): Partial<Form> {
  const fitting = (country = "") => (COUNTRIES.includes(country) ? country : "");
  const follows = form.country === "" || form.country === fitting(form.tor.country);
  return follows ? { tor, country: fitting(tor.country) } : { tor };
}

/** The way of the form, as far as the profiles have it before they are made; a new proxy is added with them. */
export function routeOf(form: Pick<Form, "routeSource" | "savedProxy" | "tor">): Route {
  if (form.routeSource === "tor") return { tor: form.tor };
  return form.routeSource === "saved" ? { proxy: form.savedProxy } : {};
}

/** The new proxies written in the form, as the service takes them. */
function writtenProxies(form: Form): string[] {
  if (form.routeSource !== "new") return [];
  if (form.mode === "bulk") return readProxyLines(form.proxies, form.protocol).urls;
  const url = proxyUrl(form.proxy, form.protocol);
  return url ? [url] : [];
}

function proxyProblem(form: Form): string | null {
  if (form.routeSource === "none" || form.routeSource === "tor") return null;
  if (form.routeSource === "saved") return form.savedProxy ? null : "create.proxy_pick";
  if (writtenProxies(form).length > 0) return null;
  return (form.mode === "bulk" ? form.proxies : form.proxy).trim() ? "create.proxy_invalid" : "create.proxy_pick";
}

/** Why the form cannot make profiles yet (a message key), or `null`; `ready`: the shown model fits the settings. */
export function problem(form: Form, ready: boolean): string | null {
  if (form.name.trim() === "") return "create.name";
  if (form.mode === "single") return proxyProblem(form) ?? (ready ? null : "preview.need");
  return form.count >= 1 && form.count <= MAX_COUNT ? proxyProblem(form) : "create.count";
}

/** The draft of the form: one profile with the model the user looked at and the values set in it, or `count` profiles
 * each with its own; the other settings are the same for all. */
export function buildDraft(form: Form, existing: string[], made: Making): Draft {
  const { locale, network, start, behavior, automation } = made;
  const common: Omit<Draft, "names"> = {
    folder: form.folder.trim() || undefined,
    tags: tagsFrom(form.tags),
    color: form.color,
    notes: form.notes,
    fingerprint: fingerprintRequest(form),
    proxies: writtenProxies(form),
    network: rerouted(network, routeOf(form)),
    start, behavior, automation,
  };
  if (form.mode === "bulk") return { ...common, names: draftNames(form.name, form.count, existing) };
  return { ...common, names: draftNames(form.name, 1, existing), locale, device: made.device, locks: made.locks };
}
