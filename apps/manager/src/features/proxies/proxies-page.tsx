import * as React from "react";
import { Globe, Plus, Search } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { asCommandError } from "@/shared/api/invoke";
import { proxiesApi } from "@/shared/api/proxies";
import type { ProxyInfo } from "@/shared/api/types";
import { useCheckService } from "@/shared/lib/check-service";
import { cn } from "@/shared/lib/cn";
import { errorText } from "@/shared/lib/error-text";
import type { PageLink } from "@/shared/lib/use-reconnect";
import { Button } from "@/shared/ui/button";
import { useConfirm } from "@/shared/ui/confirm-dialog";
import { EmptyState, LoadingState } from "@/shared/ui/empty-state";
import { FailedState } from "@/shared/ui/failed-state";
import { Progress } from "@/shared/ui/progress";
import { useToast } from "@/shared/ui/toaster";
import { AddDialog } from "./add/add-dialog";
import { filterProxies, NO_PROXY_FILTER } from "./filter";
import { LabelDialog } from "./label-dialog";
import { PROXY_COLUMNS, ProxyRow, type RowActions } from "./proxy-row";
import { Toolbar } from "./toolbar";
import { useProxies, type ProxiesState } from "./use-proxies";

function useRowActions(state: ProxiesState, label: RowActions["label"]): RowActions {
  const { t } = useI18n();
  const toast = useToast();
  const confirm = useConfirm();
  return {
    label,
    check: (proxy) => void state.check([proxy.id]),
    rotate: (proxy) =>
      void proxiesApi.rotate(proxy.id).then(state.reload, (thrown) => toast(errorText(t, asCommandError(thrown)), "error")),
    remove: async (proxy) => {
      const used = proxy.used_by > 0;
      const text = used ? t("proxies.delete_used", { count: proxy.used_by }) : t("proxies.delete_text");
      if (!(await confirm({ title: t("proxies.delete_title"), text, confirm: t("proxies.delete"), danger: true }))) return;
      const [outcome] = await proxiesApi.remove([proxy.id], used);
      if (outcome?.error) toast(errorText(t, outcome.error), "error");
      await state.reload();
    },
  };
}

function Columns() {
  const { t } = useI18n();
  return (
    <div className={cn("lx-columns grid h-10 shrink-0 items-center gap-3 px-5", PROXY_COLUMNS)}>
      {["proxy", "type", "exit", "latency", "udp", "profiles", "checked"].map((column) => <span key={column} className="truncate">{t(`proxies.col_${column}`)}</span>)}
      <span />
    </div>
  );
}

/** How far the check of the list is, along the upper edge of the table. */
function CheckProgress({ checking }: Pick<ProxiesState, "checking">) {
  const percent = checking && checking.ids.size > 0 ? (100 * (checking.progress?.done ?? 0)) / checking.ids.size : 0;
  return <div className="h-1 shrink-0 border-t border-line">{checking && <Progress percent={percent} className="h-[3px] rounded-none" />}</div>;
}

/** What stands in the table when it has no rows: nothing was added, or nothing fits the filter. */
function Nothing({ added, offline, onAdd, onReset }: { added: boolean; offline: boolean; onAdd: () => void; onReset: () => void }) {
  const { t } = useI18n();
  if (added) return <EmptyState icon={Search} title={t("proxies.nothing_title")} action={<Button variant="secondary" onClick={onReset}>{t("proxies.nothing_reset")}</Button>} />;
  return <EmptyState icon={Globe} title={t("proxies.empty_title")} text={t("proxies.empty_text")} action={<Button disabled={offline} onClick={onAdd}><Plus />{t("proxies.add")}</Button>} />;
}

/** The proxy list: exits as last checked, checks of one or all with progress, adding one or many, rotating, deleting. */
export function ProxiesPage({ offline, onReconnect }: PageLink) {
  const { t } = useI18n();
  const [service, setService] = useCheckService();
  const state = useProxies(service);
  const [filter, setFilter] = React.useState(NO_PROXY_FILTER);
  const [adding, setAdding] = React.useState(false);
  const [labelled, setLabelled] = React.useState<ProxyInfo | null>(null);
  const actions = useRowActions(state, setLabelled);
  const shown = filterProxies(state.proxies, filter);
  const added = async (ids: string[], checks: boolean) => {
    await state.reload();
    if (checks) await state.check(ids);
  };
  return (
    <div className="flex h-full flex-col">
      <Toolbar state={state} filter={filter} onFilter={setFilter} shown={shown} offline={offline} service={service} onService={setService} onAdd={() => setAdding(true)} />
      <CheckProgress checking={state.checking} />
      <Columns />
      <div role="table" data-testid="proxy-table" className="lx-list min-h-0 rounded-bl-[19px] flex-1 overflow-y-auto">
        {state.error && state.proxies.length === 0 && <FailedState error={state.error} onRetry={() => void Promise.all([state.reload(), onReconnect()])} />}
        {state.error && state.proxies.length > 0 && <p className="px-5 py-3 text-[13px] text-warning">{errorText(t, state.error)}</p>}
        {state.loading && state.proxies.length === 0 && <LoadingState text={t("link.connecting")} />}
        {!state.loading && !state.error && shown.length === 0 && (
          <Nothing added={state.proxies.length > 0} offline={offline} onAdd={() => setAdding(true)} onReset={() => setFilter(NO_PROXY_FILTER)} />
        )}
        {shown.map((proxy) => (
          <ProxyRow key={proxy.id} proxy={proxy} checking={!!state.checking?.ids.has(proxy.id)} actions={actions} />
        ))}
      </div>
      <LabelDialog proxy={labelled} onClose={() => setLabelled(null)} onSaved={() => void state.reload()} />
      <AddDialog open={adding} proxies={state.proxies} service={service} onService={setService} onClose={() => setAdding(false)}
        onAdded={(ids, checks) => void added(ids, checks)} />
    </div>
  );
}
