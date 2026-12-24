/** The new-profile form: its fields, the request of the fingerprint they describe, and the draft they make. Pure. */

import type { DeviceModel, Draft, FingerprintRequest } from "@/shared/api/types";
import { draftNames } from "../names";
import { proxyUrl, readProxyLines, type ProxyProtocol } from "@/shared/lib/proxy-lines";
import { tagsFrom } from "@/shared/lib/tags";

export type Mode = "single" | "bulk";
export type OsChoice = "host" | "windows" | "macos";
export type KindChoice = "auto" | "desktop" | "laptop";

export interface Form {
  mode: Mode;
  name: string;
  folder: string;
  tags: string;
  os: OsChoice;
  kind: KindChoice;
  /** Two-letter code; empty: chosen by the service. */
  country: string;
  likeHost: boolean;
  /** One profile: one proxy (optional). */
  proxy: string;
  /** Many profiles: how many, and their proxies, one per line. */
  count: number;
  proxies: string;
  /** For lines without a scheme. */
  protocol: ProxyProtocol;
}

export const MAX_COUNT = 1000;

export function emptyForm(name: string, folder: string): Form {
  return {
    mode: "single", name, folder, tags: "", os: "host", kind: "auto", country: "", likeHost: false,
    proxy: "", count: 10, proxies: "", protocol: "http",
  };
}

/** What the generated models must fit. */
export function fingerprintRequest(form: Pick<Form, "os" | "kind" | "country" | "likeHost">): FingerprintRequest {
  return {
    os: form.os === "host" ? undefined : form.os,
    class: form.kind === "auto" ? undefined : form.kind,
    country: form.country || undefined,
    like_host: form.likeHost,
  };
}

/** Why the form cannot make profiles yet (a message key), or `null`. */
export function problem(form: Form, preview: DeviceModel | null): string | null {
  if (form.name.trim() === "") return "create.name";
  if (form.mode === "single") {
    if (form.proxy.trim() !== "" && !proxyUrl(form.proxy, form.protocol)) return "create.proxy_invalid";
    return preview ? null : "preview.need";
  }
  return form.count >= 1 && form.count <= MAX_COUNT ? null : "create.count";
}

/** The draft of the form: one profile with the model the user looked at and the values fixed in it, or `count` profiles with their own. */
export function buildDraft(form: Form, existing: string[], preview: DeviceModel | null, locks: string[] = []): Draft {
  const common = {
    folder: form.folder.trim() || undefined,
    tags: tagsFrom(form.tags),
    fingerprint: fingerprintRequest(form),
  };
  if (form.mode === "single") {
    const proxy = form.proxy.trim() ? proxyUrl(form.proxy, form.protocol) : null;
    return { ...common, names: draftNames(form.name, 1, existing), device: preview ?? undefined, locks, proxies: proxy ? [proxy] : [] };
  }
  const { urls } = readProxyLines(form.proxies, form.protocol);
  return { ...common, names: draftNames(form.name, form.count, existing), proxies: urls };
}
