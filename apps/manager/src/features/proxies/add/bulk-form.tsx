import { useI18n } from "@/i18n/i18n";
import type { ProxyImportResult } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { errorText } from "@/shared/lib/error-text";
import { PROTOCOLS } from "@/shared/lib/proxy-lines";
import { controlClass, Field, Input } from "@/shared/ui/input";
import { Select } from "@/shared/ui/select";
import { Switch } from "@/shared/ui/switch";
import { ServiceSelect } from "../service-select";
import type { Bulk } from "./use-bulk";

const TYPES = PROTOCOLS.map((protocol) => ({ value: protocol, label: protocol.toUpperCase() }));

/** The service's reason for a line whose proxy is in the list already; every other one means it is not a proxy. */
const LISTED = "already in the list";

function Lines({ bulk }: { bulk: Bulk }) {
  const { t, tp } = useI18n();
  const { urls, rejected } = bulk.lines;
  return (
    <div className="flex flex-col gap-1.5">
      <span className="text-[12px] font-medium tracking-wide text-text-2">{t("proxies.lines")}</span>
      <textarea autoFocus value={bulk.text} rows={bulk.result ? 4 : 6} spellCheck={false} aria-label={t("proxies.lines")} onChange={(event) => bulk.setText(event.target.value)}
        placeholder={"socks5://user:pass@203.0.113.5:1080\n198.51.100.7:8080:user:pass\n198.51.100.8:8080"}
        className={cn(controlClass, "h-auto resize-none py-2 font-mono text-[12px] leading-5")} />
      <span data-testid="lines-read" className="flex flex-wrap gap-x-3 text-[12px] text-text-3">
        {urls.length === 0 && rejected.length === 0 ? t("proxies.lines_hint") : <span className={cn(urls.length > 0 && "text-success")}>{tp("proxies.lines_read", urls.length)}</span>}
        {rejected.length > 0 && <span className="text-warning">{t("create.proxies_rejected", { lines: rejected.slice(0, 12).join(", ") + (rejected.length > 12 ? "…" : "") })}</span>}
      </span>
    </div>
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
          <ul className="max-h-32 overflow-y-auto text-[12px] text-text-2">
            {result.skipped.map(({ line, reason }) => <li key={line} title={reason}>{t("proxies.line", { line })}: {t(reason === LISTED ? "proxies.line_listed" : "proxies.line_wrong")}</li>)}
          </ul>
        </>
      )}
    </div>
  );
}

/** What the lines leave open, their tags, and whether the added ones are checked at once. */
function Choices({ bulk, service, onService }: { bulk: Bulk; service: string; onService: (service: string) => void }) {
  const { t } = useI18n();
  return (
    <>
      <div className="grid grid-cols-2 gap-3">
        <Field label={t("proxies.default_type")}>
          <Select value={bulk.protocol} choices={TYPES} onChange={bulk.setProtocol} />
        </Field>
        <Field label={t("create.tags")}>
          <Input value={bulk.tags} placeholder="eu, mobile" onChange={(event) => bulk.setTags(event.target.value)} />
        </Field>
      </div>
      <div className="flex items-center gap-3 rounded-[12px] border border-white/[0.07] bg-surface-2/50 p-3">
        <label className="flex min-w-0 flex-1 cursor-pointer items-center gap-3 text-[13px]">
          <Switch data-testid="check-after" checked={bulk.checks} onCheckedChange={bulk.setChecks} />
          {t("proxies.check_after")}
        </label>
        <ServiceSelect value={service} onChange={onService} disabled={!bulk.checks} className="h-8 w-[200px] shrink-0 text-[13px]" />
      </div>
    </>
  );
}

/** Many proxies, one per line: what was read is counted while typing, and what was not added is listed. */
export function BulkForm(props: { bulk: Bulk; service: string; onService: (service: string) => void }) {
  const { t } = useI18n();
  const { bulk } = props;
  return (
    <div className="flex flex-col gap-3.5">
      <Lines bulk={bulk} />
      {bulk.error && <p className="text-[13px] text-warning">{errorText(t, bulk.error)}</p>}
      {bulk.result ? <Report result={bulk.result} /> : <Choices {...props} />}
    </div>
  );
}
