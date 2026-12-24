import { Globe, LoaderCircle, Plus, RefreshCw, X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProxyInfo } from "@/shared/api/types";
import { Button } from "@/shared/ui/button";
import { PageHeader } from "@/shared/ui/page-header";
import { SearchInput } from "@/shared/ui/search-input";
import { Segmented } from "@/shared/ui/segmented";
import type { ProxyFilter, StateChoice } from "./filter";
import { ServiceSelect } from "./service-select";
import type { ProxiesState } from "./use-proxies";

interface ToolbarProps {
  state: ProxiesState;
  filter: ProxyFilter;
  onFilter: (filter: ProxyFilter) => void;
  shown: ProxyInfo[];
  service: string;
  onService: (service: string) => void;
  onAdd: () => void;
}

/** The check of everything shown, or the progress of the one that runs. */
function CheckAll({ state, shown }: Pick<ToolbarProps, "state" | "shown">) {
  const { t } = useI18n();
  if (!state.checking) {
    return (
      <Button data-testid="proxies-check-all" size="sm" variant="secondary" className="h-9" disabled={shown.length === 0} onClick={() => void state.check(shown.map((proxy) => proxy.id))}>
        <RefreshCw />{t("proxies.check_all")}
      </Button>
    );
  }
  return (
    <>
      <span data-testid="check-progress" className="flex items-center gap-1.5 text-[13px] text-text-2 tabular-nums">
        <LoaderCircle className="size-4 animate-spin-slow" />
        {t("proxies.check_progress", { done: state.checking.progress?.done ?? 0, total: state.checking.ids.size })}
      </span>
      <Button size="sm" variant="ghost" className="h-9" onClick={state.cancelCheck}><X />{t("proxies.cancel")}</Button>
    </>
  );
}

/** The proxy page's header: how many, check and add; then the search, the state filter and the service of the checks. */
export function Toolbar({ state, filter, onFilter, shown, service, onService, onAdd }: ToolbarProps) {
  const { t, tp } = useI18n();
  const total = state.proxies.length;
  const states: { value: StateChoice; label: string }[] = [
    { value: "all", label: t("filter.all") },
    { value: "working", label: t("proxies.state_working") },
    { value: "failed", label: t("proxies.state_failed") },
  ];
  const actions = (
    <>
      <CheckAll state={state} shown={shown} />
      <Button data-testid="proxies-add" size="sm" className="h-9" onClick={onAdd}><Plus />{t("proxies.add")}</Button>
    </>
  );
  return (
    <PageHeader icon={Globe} title={t("proxies.title")} count={shown.length === total ? tp("proxies.total", total) : t("proxies.count", { shown: shown.length, total })} actions={actions}>
      <SearchInput testId="proxies-search" label={t("proxies.search")} value={filter.search} className="max-w-[360px]" onValue={(search) => onFilter({ ...filter, search })} />
      <Segmented compact testId="proxy-state" value={filter.state} options={states} onChange={(next) => onFilter({ ...filter, state: next })} />
      <div className="ml-auto flex shrink-0 items-center gap-2">
        <span className="text-[12px] text-text-3">{t("proxies.service")}</span>
        <ServiceSelect value={service} onChange={onService} className="h-9 w-[172px] text-[13px]" />
      </div>
    </PageHeader>
  );
}
