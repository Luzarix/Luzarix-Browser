import * as React from "react";
import { asCommandError } from "@/shared/api/invoke";
import { proxiesApi } from "@/shared/api/proxies";
import type { CommandError, ProxyImportResult } from "@/shared/api/types";
import { PROTOCOLS, plainLines, readProxyLines, type ProxyLines, type ProxyProtocol } from "@/shared/lib/proxy-lines";
import { tagsFrom } from "@/shared/lib/tags";

export interface Bulk {
  text: string;
  setText: (text: string) => void;
  /** The type of the lines that do not name one. */
  protocol: ProxyProtocol;
  setProtocol: (protocol: ProxyProtocol) => void;
  tags: string;
  setTags: (tags: string) => void;
  /** Whether the added ones are checked at once. */
  checks: boolean;
  setChecks: (checks: boolean) => void;
  lines: ProxyLines;
  /** What was added, until the text changes. */
  result: ProxyImportResult | null;
  busy: boolean;
  error: CommandError | null;
  /** Adds the lines; resolves with what came of them, `null` when the service refused (`error` says why). */
  add: () => Promise<ProxyImportResult | null>;
  clear: () => void;
}

/** The form of many proxies, one per line. */
export function useBulk(): Bulk {
  const [text, setText] = React.useState("");
  const [protocol, setProtocol] = React.useState<ProxyProtocol>(PROTOCOLS[0]);
  const [tags, setTags] = React.useState("");
  const [checks, setChecks] = React.useState(true);
  const [result, setResult] = React.useState<ProxyImportResult | null>(null);
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<CommandError | null>(null);
  const lines = React.useMemo(() => readProxyLines(text, protocol), [text, protocol]);
  const write = (next: string) => {
    setText(next);
    setResult(null);
    setError(null);
  };
  const add = async () => {
    setBusy(true);
    try {
      const done = await proxiesApi.import(plainLines(text, protocol), protocol, tagsFrom(tags));
      setResult(done);
      setError(null);
      return done;
    } catch (thrown) {
      setError(asCommandError(thrown));
      return null;
    } finally {
      setBusy(false);
    }
  };
  return { text, setText: write, protocol, setProtocol, tags, setTags, checks, setChecks, lines, result, busy, error, add, clear: () => write("") };
}
