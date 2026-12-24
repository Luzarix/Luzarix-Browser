import * as React from "react";
import { asCommandError } from "@/shared/api/invoke";
import { proxiesApi } from "@/shared/api/proxies";
import type { CommandError, ProxyCheck, ProxyInfo } from "@/shared/api/types";
import { PROTOCOLS, partsUrl, readProxy, type ProxyParts } from "@/shared/lib/proxy-lines";
import { tagsFrom } from "@/shared/lib/tags";
import { isListed } from "../filter";

/** The fields of one proxy added by hand. */
export interface SingleFields extends ProxyParts {
  name: string;
  tags: string;
  rotate: string;
}

const EMPTY: SingleFields = { protocol: PROTOCOLS[0], host: "", port: "", user: "", password: "", name: "", tags: "", rotate: "" };

/** What the check of the address in the fields said. */
export type Checked = { state: "none" } | { state: "running" } | { state: "done"; check: ProxyCheck } | { state: "error"; error: CommandError };

export interface Single {
  fields: SingleFields;
  change: (patch: Partial<SingleFields>) => void;
  /** Takes a whole proxy apart into the fields; false when the text is not one. */
  paste: (text: string) => boolean;
  /** The proxy as a URL, `null` while the fields are not one. */
  url: string | null;
  listed: boolean;
  checked: Checked;
  check: () => Promise<void>;
  busy: boolean;
  error: CommandError | null;
  /** Adds the proxy; resolves with its id, `null` when it could not be added (`error` says why). */
  add: () => Promise<string | null>;
  clear: () => void;
}

/** The form of one proxy: its fields, the check of what they say, and adding it to the list. */
export function useSingle(known: ProxyInfo[], service: string): Single {
  const [fields, setFields] = React.useState(EMPTY);
  const [result, setResult] = React.useState<{ of: string; checked: Checked }>({ of: "", checked: { state: "none" } });
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<CommandError | null>(null);
  const url = partsUrl(fields);
  // A result belongs to the address and the service it was asked with.
  const asked = `${service} ${url ?? ""}`;
  const change = (patch: Partial<SingleFields>) => setFields((now) => ({ ...now, ...patch }));
  const paste = (text: string) => {
    const parts = readProxy(text, fields.protocol);
    if (parts) change(parts);
    return parts !== null;
  };
  const check = async () => {
    if (!url) return;
    const tell = (checked: Checked) => setResult((now) => (checked.state === "running" || now.of === asked ? { of: asked, checked } : now));
    tell({ state: "running" });
    await proxiesApi.checkUrl(url, service).then(
      (done) => tell({ state: "done", check: done }),
      (thrown) => tell({ state: "error", error: asCommandError(thrown) }),
    );
  };
  const clear = () => {
    setFields(EMPTY);
    setError(null);
  };
  const add = async () => {
    if (!url) return null;
    setBusy(true);
    setError(null);
    try {
      const { id } = await proxiesApi.add({ url, name: fields.name.trim() || undefined, tags: tagsFrom(fields.tags), rotate_url: fields.rotate.trim() || undefined });
      return id;
    } catch (thrown) {
      setError(asCommandError(thrown));
      return null;
    } finally {
      setBusy(false);
    }
  };
  return { fields, change, paste, url, listed: isListed(known, fields), checked: result.of === asked ? result.checked : { state: "none" }, check, busy, error, add, clear };
}
