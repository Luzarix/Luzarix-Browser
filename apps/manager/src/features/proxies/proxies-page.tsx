import * as React from "react";
import { Globe, LoaderCircle, Plus, RefreshCw, Search, X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { asCommandError } from "@/shared/api/invoke";
import { proxiesApi } from "@/shared/api/proxies";
import type { ProxyInfo } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { errorText } from "@/shared/lib/error-text";
import { Button } from "@/shared/ui/button";
import { useConfirm } from "@/shared/ui/confirm-dialog";
import { EmptyState } from "@/shared/ui/empty-state";
import { Input } from "@/shared/ui/input";
import { useToast } from "@/shared/ui/toaster";
import { AddDialog } from "./add-dialog";
import { LabelDialog } from "./label-dialog";
import { PROXY_COLUMNS, ProxyRow, type RowActions } from "./proxy-row";
import { useProxies, type ProxiesState } from "./use-proxies";

function matches(proxy: ProxyInfo, search: string): boolean {
  const text = `${proxy.name ?? ""} ${proxy.host}:${proxy.port} ${proxy.protocol} ${proxy.last_check?.exit?.country ?? ""} ${proxy.tags?.join(" ") ?? ""}`;
  return text.toLowerCase().includes(search.trim().toLowerCase());
}

function Toolbar({ state, search, onSearch, onAdd, shown }: {
  state: ProxiesState; search: string; onSearch: (text: string) => void; onAdd: () => void; shown: ProxyInfo[];
}) {
  const { t } = useI18n();
  const progress = state.checking?.progress;
  return (
    <div className="flex flex-wrap items-center gap-2 px-4 py-3">
      <h1 className="mr-2 text-[17px] font-semibold tracking-tight">{t("proxies.title")}</h1>
      <div className="relative w-64">
        <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-text-3" />
        <Input data-testid="proxies-search" value={search} onChange={(event) => onSearch(event.target.value)} placeholder={t("proxies.search")} className="h-9 pl-9" />
      </div>
      <span className="text-[12px] text-text-3">{t("proxies.count", { shown: shown.length, total: state.proxies.length })}</span>
      <div className="ml-auto flex items-center gap-2">
        {state.checking ? (
          <>
            <span data-testid="check-progress" className="flex items-center gap-1.5 text-[13px] text-text-2">
              <LoaderCircle className="size-4 animate-spin-slow" />
              {t("proxies.check_progress", { done: progress?.done ?? 0, total: state.checking.ids.size })}
            </span>
            <Button size="sm" variant="ghost" onClick={state.cancelCheck}><X />{t("proxies.cancel")}</Button>
          </>
        ) : (
          <Button data-testid="proxies-check-all" size="sm" variant="secondary" disabled={shown.length === 0} onClick={() => void state.check(shown.map((p) => p.id))}>
            <RefreshCw />{t("proxies.check_all")}
          </Button>
        )}
        <Button data-testid="proxies-add" size="sm" onClick={onAdd}><Plus />{t("proxies.add")}</Button>
      </div>
    </div>
  );
}

function useRowActions(state: ProxiesState, label: RowActions["label"]): RowActions {
  const { t } = useI18n();
  const toast = useToast();
  const confirm = useConfirm();
  return {
    label,
    check: (proxy) => void state.check([proxy.id]),
    rotate: (proxy) =>
      void proxiesApi.rotate(proxy.id).then(state.reload, (thrown) => toast(errorText(t, asCommandError(thrown)))),
    remove: async (proxy) => {
      const used = proxy.used_by > 0;
      const text = used ? t("proxies.delete_used", { count: proxy.used_by }) : t("proxies.delete_text");
      if (!(await confirm({ title: t("proxies.delete_title"), text, confirm: t("proxies.delete"), danger: true }))) return;
      const [outcome] = await proxiesApi.remove([proxy.id], used);
      if (outcome?.error) toast(errorText(t, outcome.error));
      await state.reload();
    },
  };
}

/** The proxy list: exits as last checked, checks of one or all with progress, adding many, rotating, deleting. */
export function ProxiesPage() {
  const { t } = useI18n();
  const state = useProxies();
  const [search, setSearch] = React.useState("");
  const [adding, setAdding] = React.useState(false);
  const [labelled, setLabelled] = React.useState<ProxyInfo | null>(null);
  const actions = useRowActions(state, setLabelled);
  const shown = state.proxies.filter((proxy) => matches(proxy, search));
  const add = <Button size="sm" onClick={() => setAdding(true)}><Plus />{t("proxies.add")}</Button>;
  return (
    <div className="flex h-full flex-col">
      <Toolbar state={state} search={search} onSearch={setSearch} onAdd={() => setAdding(true)} shown={shown} />
      <div className={cn("grid gap-3 border-y border-white/[0.05] px-4 py-2 text-[11px] font-semibold tracking-wider text-text-3 uppercase", PROXY_COLUMNS)}>
        {["proxy", "type", "exit", "latency", "udp", "profiles", "checked"].map((column) => <span key={column}>{t(`proxies.col_${column}`)}</span>)}
        <span />
      </div>
      <div role="table" data-testid="proxy-table" className="min-h-0 flex-1 overflow-y-auto">
        {state.error && <p className="px-4 py-3 text-[13px] text-warning">{errorText(t, state.error)}</p>}
        {!state.loading && state.proxies.length === 0 && (
          <EmptyState icon={Globe} title={t("proxies.empty_title")} text={t("proxies.empty_text")} action={add} />
        )}
        {shown.map((proxy) => (
          <ProxyRow key={proxy.id} proxy={proxy} checking={!!state.checking?.ids.has(proxy.id)} actions={actions} />
        ))}
      </div>
      <LabelDialog proxy={labelled} onClose={() => setLabelled(null)} onSaved={() => void state.reload()} />
      <AddDialog open={adding} onClose={() => setAdding(false)} onAdded={() => void state.reload()} />
    </div>
  );
}
