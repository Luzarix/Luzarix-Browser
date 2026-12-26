import { LoaderCircle, Plus, X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { liveApi, type Page } from "@/shared/api/live";
import { cn } from "@/shared/lib/cn";
import { Button } from "@/shared/ui/button";
import { shownAddress } from "./address";

function PageTab({ id, page, single }: { id: string; page: Page; single: boolean }) {
  const { t } = useI18n();
  const title = page.title || shownAddress(page.url) || t("live.new_page");
  return (
    <div role="tab" aria-selected={page.active} data-testid="live-tab" title={title}
      className={cn(
        "group flex h-8 max-w-52 min-w-24 flex-1 cursor-default items-center gap-1.5 rounded-t-[11px] pr-1.5 pl-3 text-[12.5px] transition-colors duration-100",
        page.active ? "bg-surface-2 font-medium text-foreground shadow-[inset_0_2px_0_var(--lx-blue-400)]" : "text-text-2 hover:bg-white/[0.055] hover:text-foreground",
      )}
      onMouseDown={(event) => event.button === 0 && !page.active && void liveApi.activatePage(id, page.id)}
      onAuxClick={(event) => event.button === 1 && !single && void liveApi.closePage(id, page.id)}
    >
      {page.loading && <LoaderCircle className="size-3 shrink-0 animate-spin-slow text-brand-300" />}
      <span className="min-w-0 flex-1 truncate">{title}</span>
      {/* The browser ends with its last tab: that is what "Stop" in the profile list is for. */}
      {!single && (
        <button type="button" aria-label={t("live.close_page")} title={t("live.close_page")}
          className="grid size-5 shrink-0 place-items-center rounded-full opacity-0 group-hover:opacity-100 hover:bg-white/10 focus-visible:opacity-100"
          onMouseDown={(event) => event.stopPropagation()} onClick={() => void liveApi.closePage(id, page.id)}>
          <X className="size-3" />
        </button>
      )}
    </div>
  );
}

/** The tabs of the profile above its page. */
export function PageTabs({ id, pages }: { id: string; pages: Page[] }) {
  const { t } = useI18n();
  return (
    <div role="tablist" className="flex h-10 shrink-0 items-end gap-0.5 overflow-hidden px-2">
      {pages.map((page) => <PageTab key={page.id} id={id} page={page} single={pages.length === 1} />)}
      <Button variant="ghost" size="icon-sm" className="mb-0.5" aria-label={t("live.new_page")} title={t("live.new_page")}
        onClick={() => void liveApi.openPage(id)}><Plus /></Button>
    </div>
  );
}
