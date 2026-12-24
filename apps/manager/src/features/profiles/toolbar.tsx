import * as React from "react";
import { AppWindow, FileInput, LayoutGrid, Plus, Rows3 } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { OsName } from "@/shared/api/types";
import { Button } from "@/shared/ui/button";
import { PageHeader } from "@/shared/ui/page-header";
import { SearchInput } from "@/shared/ui/search-input";
import { Segmented } from "@/shared/ui/segmented";
import { Select } from "@/shared/ui/select";
import type { Filter, StatusChoice } from "./filters";
import type { PageView } from "./use-page";

interface ToolbarProps {
  view: PageView;
  onView: (view: PageView) => void;
  filter: Filter;
  onFilter: (filter: Filter) => void;
  shown: number;
  total: number;
  /** Whether the list was read, so that its count is true. */
  read: boolean;
  /** Without the service nothing can be created or imported. */
  offline: boolean;
  searchRef: React.RefObject<HTMLInputElement | null>;
  onCreate: () => void;
  onImport: () => void;
}

/** The profile page's header: how many, new and import; then the search, the filters and the view. */
export function Toolbar({ view, onView, filter, onFilter, shown, total, read, offline, searchRef, onCreate, onImport }: ToolbarProps) {
  const { t, tp } = useI18n();
  const statuses: { value: StatusChoice; label: string }[] = [
    { value: "all", label: t("filter.all") },
    { value: "running", label: t("filter.running") },
    { value: "stopped", label: t("filter.stopped") },
  ];
  const systems: { value: "all" | OsName; label: string }[] = [
    { value: "all", label: t("filter.os_any") },
    { value: "windows", label: t("os.windows") },
    { value: "macos", label: t("os.macos") },
  ];
  const views = [
    { value: "table" as const, label: t("view.table"), icon: <Rows3 /> },
    { value: "screens" as const, label: t("view.screens"), icon: <LayoutGrid /> },
  ];
  const count = shown === total ? tp("profiles.count", total) : t("profiles.shown", { shown, total });
  const actions = (
    <>
      <Button data-testid="profiles-import" variant="secondary" disabled={offline} onClick={onImport}><FileInput />{t("profiles.import")}</Button>
      <Button disabled={offline} onClick={onCreate} title="Ctrl+N"><Plus />{t("profiles.create")}</Button>
    </>
  );
  return (
    <PageHeader icon={AppWindow} title={t("profiles.title")} count={read ? count : undefined} actions={actions}>
      <SearchInput testId="profiles-search" inputRef={searchRef} label={t("profiles.search")} value={filter.search} className="max-w-[360px]"
        onValue={(search) => onFilter({ ...filter, search })} />
      <Segmented compact testId="status-filter" value={filter.status} options={statuses} onChange={(status) => onFilter({ ...filter, status })} />
      <Select aria-label={t("column.os")} value={filter.os} choices={systems} onChange={(os) => onFilter({ ...filter, os })} className="h-9 w-[128px] shrink-0 rounded-full text-[13px]" />
      <Segmented compact iconsOnly testId="view-choice" value={view} options={views} onChange={onView} className="ml-auto" />
    </PageHeader>
  );
}
