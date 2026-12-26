import * as React from "react";
import { AppWindow, Globe, Server, Settings } from "lucide-react";
import { useService, type LinkState } from "@/features/service/use-service";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import type { Hue } from "@/shared/ui/icon-plate";
import { LanguageMenu } from "./language-menu";

export type Page = "profiles" | "proxies" | "settings" | "service";

/** The light of each screen: its item here, its sheet and its icon. */
export const PAGE_HUES: Record<Page, Hue> = { profiles: "brand", proxies: "cyan", settings: "violet", service: "success" };

const PAGES: { page: Page; label: string; icon: React.ComponentType<{ className?: string }> }[] = [
  { page: "profiles", label: "nav.profiles", icon: AppWindow },
  { page: "proxies", label: "nav.proxies", icon: Globe },
  { page: "settings", label: "nav.settings", icon: Settings },
  { page: "service", label: "nav.service", icon: Server },
];

/** Height of an item with the gap under it, CSS pixels: the light behind the active one slides by it. */
const STEP = 64;

/** The lit panel under the active screen; it slides to the next one instead of jumping. */
function ActiveLight({ index }: { index: number }) {
  return (
    <span
      aria-hidden
      data-hue={PAGE_HUES[PAGES[index].page]}
      style={{ transform: `translateY(${index * STEP}px)` }}
      className="absolute inset-x-0 top-0 h-[60px] transition-transform duration-[120ms] ease-lx"
    >
      <span className="lx-lit absolute inset-0 rounded-[15px] shadow-e1" />
    </span>
  );
}

const LINK_LOOK: Record<LinkState, string> = {
  connected: "bg-success",
  connecting: "animate-pulse-soft bg-warning",
  offline: "bg-danger",
};

/** What an item tells beside its name: how many profiles run, whether the service answers. */
function Mark({ page }: { page: Page }) {
  const { link, view } = useService();
  const running = view?.status.running ?? 0;
  if (page === "service") return <span className={cn("absolute top-0 -right-2 size-2 rounded-full", LINK_LOOK[link])} />;
  if (page !== "profiles" || running === 0) return null;
  return (
    <span data-testid="nav-running" className="absolute -top-1.5 -right-3.5 grid h-4 min-w-4 animate-pop place-items-center rounded-full bg-success px-1 text-[10px] leading-none font-bold text-ink tabular-nums">
      {running > 99 ? "99+" : running}
    </span>
  );
}

function Item({ page, label, icon: Icon, active, onClick }: { page: Page; label: string; icon: React.ComponentType<{ className?: string }>; active: boolean; onClick: () => void }) {
  return (
    <button
      type="button"
      aria-label={label}
      aria-current={active ? "page" : undefined}
      data-hue={PAGE_HUES[page]}
      onClick={onClick}
      className={cn(
        "group relative flex h-[60px] w-full cursor-pointer flex-col items-center justify-center gap-1.5 rounded-[15px] outline-none transition-[background,color] duration-100 focus-visible:shadow-glow",
        active ? "text-white" : "text-text-2 hover:bg-white/[0.055] hover:text-foreground",
      )}
    >
      <span className="relative">
        <Icon className={cn("size-[21px]", active && "text-(--hue-ink)")} />
        <Mark page={page} />
      </span>
      <span className="text-[11px] leading-none font-medium">{label}</span>
    </button>
  );
}

/** The sidebar: the screens with their names, and the language at its foot. */
export function Nav({ page, onPage }: { page: Page; onPage: (page: Page) => void }) {
  const { t } = useI18n();
  return (
    <nav className="relative z-10 mx-2 mb-2 flex w-[78px] shrink-0 flex-col pt-1">
      <div className="relative flex flex-col gap-1">
        <ActiveLight index={PAGES.findIndex((each) => each.page === page)} />
        {PAGES.map(({ page: target, label, icon }) => (
          <Item key={target} page={target} label={t(label)} icon={icon} active={page === target} onClick={() => onPage(target)} />
        ))}
      </div>
      <div className="mt-auto flex flex-col gap-1.5">
        <span className="mx-3 h-px bg-white/[0.09]" />
        <LanguageMenu />
      </div>
    </nav>
  );
}
