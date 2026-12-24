import * as React from "react";
import { FileInput, Plus, Search, X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { OsName } from "@/shared/api/types";
import { Button } from "@/shared/ui/button";
import { Chip } from "@/shared/ui/chip";
import { Input } from "@/shared/ui/input";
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
  searchRef: React.RefObject<HTMLInputElement | null>;
  onCreate: () => void;
  onImport: () => void;
}

function SearchBox({ value, onChange, searchRef }: { value: string; onChange: (value: string) => void; searchRef: ToolbarProps["searchRef"] }) {
  const { t } = useI18n();
  return (
    <div className="relative max-w-[320px] min-w-[170px] flex-1">
      <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-text-3" />
      <Input
        ref={searchRef}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        onKeyDown={(event) => event.key === "Escape" && onChange("")}
        placeholder={t("profiles.search")}
        aria-label={t("profiles.search")}
        data-testid="profiles-search"
        className="h-9 pr-8 pl-9"
      />
      {value && (
        <button type="button" aria-label={t("profiles.search_clear")} onClick={() => onChange("")} className="absolute top-1/2 right-2.5 -translate-y-1/2 text-text-3 hover:text-foreground">
          <X className="size-3.5" />
        </button>
      )}
    </div>
  );
}

/** Title, counts, search, filters and the main action of the profile page. */
export function Toolbar({ view, onView, filter, onFilter, shown, total, searchRef, onCreate, onImport }: ToolbarProps) {
  const { t, tp } = useI18n();
  const statuses: { value: StatusChoice; label: string }[] = [
    { value: "all", label: t("filter.all") },
    { value: "running", label: t("filter.running") },
    { value: "stopped", label: t("filter.stopped") },
  ];
  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-2 px-5 pt-4 pb-3">
      <h1 className="text-[19px] font-semibold tracking-tight">{t("profiles.title")}</h1>
      <Chip>{shown === total ? tp("profiles.count", total) : t("profiles.shown", { shown, total })}</Chip>
      <Button size="sm" onClick={onCreate} title="Ctrl+N" className="h-9">
        <Plus />
        {t("profiles.create")}
      </Button>
      <Button data-testid="profiles-import" size="sm" variant="secondary" onClick={onImport} className="h-9">
        <FileInput />
        {t("profiles.import")}
      </Button>
      <Segmented
        compact
        testId="view-choice"
        value={view}
        options={[
          { value: "table", label: t("view.table") },
          { value: "screens", label: t("view.screens") },
        ]}
        onChange={onView}
      />
      {/* Its own line when the window is too narrow for both halves. */}
      <div className="ml-auto flex flex-auto items-center justify-end gap-2">
        <SearchBox value={filter.search} onChange={(search) => onFilter({ ...filter, search })} searchRef={searchRef} />
        <Segmented compact testId="status-filter" value={filter.status} options={statuses} onChange={(status) => onFilter({ ...filter, status })} />
        <Select
          value={filter.os}
          aria-label={t("column.os")}
          onChange={(event) => onFilter({ ...filter, os: event.target.value as "all" | OsName })}
          className="h-9 w-[120px]"
        >
          <option value="all">{t("filter.os_any")}</option>
          <option value="windows">{t("os.windows")}</option>
          <option value="macos">{t("os.macos")}</option>
        </Select>
      </div>
    </div>
  );
}
