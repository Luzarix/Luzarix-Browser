import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { asCommandError } from "@/shared/api/invoke";
import { proxiesApi } from "@/shared/api/proxies";
import type { CommandError, ProxyImportResult, ProxyProtocol } from "@/shared/api/types";
import { errorText } from "@/shared/lib/error-text";
import { Button } from "@/shared/ui/button";
import { Dialog } from "@/shared/ui/dialog";
import { Field } from "@/shared/ui/input";
import { Select } from "@/shared/ui/select";

const PROTOCOLS: ProxyProtocol[] = ["socks5", "http", "https", "socks4"];

function Lines({ text, onText }: { text: string; onText: (text: string) => void }) {
  const { t } = useI18n();
  return (
    <Field label={t("proxies.lines")} hint={t("proxies.lines_hint")}>
      <textarea value={text} rows={8} onChange={(event) => onText(event.target.value)} spellCheck={false}
        placeholder={"socks5://user:pass@203.0.113.5:1080\n198.51.100.7:8080:user:pass"}
        className="min-h-40 w-full rounded-[10px] border border-line bg-surface-2/70 px-3 py-2 font-mono text-[13px] focus:border-brand-400/70 focus:outline-none" />
    </Field>
  );
}

function Report({ result }: { result: ProxyImportResult }) {
  const { t, tp } = useI18n();
  return (
    <div data-testid="import-report" className="flex flex-col gap-2 rounded-[12px] border border-white/[0.07] bg-surface-2/50 p-3 text-[13px]">
      <p className="text-success">{tp("proxies.added", result.added.length)}</p>
      {result.skipped.length > 0 && (
        <>
          <p className="text-warning">{tp("proxies.skipped", result.skipped.length)}</p>
          <ul className="max-h-40 overflow-y-auto text-[12px] text-text-2">
            {result.skipped.map((line) => <li key={line.line}>{t("proxies.line", { line: line.line })}: {line.reason}</li>)}
          </ul>
        </>
      )}
    </div>
  );
}

/** Adds proxies: one per line, any count; lines without a scheme take the chosen type; rejected lines are listed. */
export function AddDialog({ open, onClose, onAdded }: { open: boolean; onClose: () => void; onAdded: () => void }) {
  const { t } = useI18n();
  const [text, setText] = React.useState("");
  const [protocol, setProtocol] = React.useState<ProxyProtocol>("socks5");
  const [result, setResult] = React.useState<ProxyImportResult | null>(null);
  const [error, setError] = React.useState<CommandError | null>(null);
  const [busy, setBusy] = React.useState(false);
  const close = () => {
    setText("");
    setResult(null);
    setError(null);
    onClose();
  };
  const submit = async () => {
    setBusy(true);
    try {
      const done = await proxiesApi.import(text, protocol);
      setResult(done);
      setError(null);
      if (done.skipped.length === 0) setText("");
      onAdded();
    } catch (thrown) {
      setError(asCommandError(thrown));
    } finally {
      setBusy(false);
    }
  };
  const footer = (
    <>
      <Button variant="ghost" onClick={close}>{t("proxies.close")}</Button>
      <Button data-testid="proxies-import" disabled={busy || text.trim() === ""} onClick={() => void submit()}>{t("proxies.add_submit")}</Button>
    </>
  );
  return (
    <Dialog open={open} onOpenChange={(next) => !next && close()} title={t("proxies.add_title")} description={t("proxies.add_text")} footer={footer}>
      <div className="flex flex-col gap-4">
        <Lines text={text} onText={setText} />
        <Field label={t("proxies.default_type")}>
          <Select value={protocol} onChange={(event) => setProtocol(event.target.value as ProxyProtocol)}>
            {PROTOCOLS.map((each) => <option key={each} value={each}>{each.toUpperCase()}</option>)}
          </Select>
        </Field>
        {error && <p className="text-[13px] text-warning">{errorText(t, error)}</p>}
        {result && <Report result={result} />}
      </div>
    </Dialog>
  );
}
