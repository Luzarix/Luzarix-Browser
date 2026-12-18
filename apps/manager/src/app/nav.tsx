import * as React from "react";
import { AppWindow, Globe, Languages, Server, Settings } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { Tooltip } from "@/shared/ui/tooltip";

export type Page = "profiles" | "proxies" | "settings" | "service";

const PAGES: { page: Page; label: string; icon: React.ComponentType<{ className?: string }> }[] = [
  { page: "profiles", label: "nav.profiles", icon: AppWindow },
  { page: "proxies", label: "nav.proxies", icon: Globe },
  { page: "settings", label: "nav.settings", icon: Settings },
  { page: "service", label: "nav.service", icon: Server },
];

function RailButton({ label, active, onClick, children }: { label: string; active?: boolean; onClick: () => void; children: React.ReactNode }) {
  return (
    <Tooltip label={label} side="right">
      <button
        type="button"
        aria-label={label}
        aria-current={active}
        onClick={onClick}
        className={cn(
          "grid size-10 place-items-center rounded-[12px] transition-[background,color,box-shadow] duration-200 ease-lx",
          active
            ? "bg-white/[0.08] text-brand-300 shadow-[inset_0_1px_0_rgba(255,255,255,.05),0_0_24px_-8px_rgba(91,140,255,.9)]"
            : "text-text-2 hover:bg-white/[0.05] hover:text-foreground",
        )}
      >
        {children}
      </button>
    </Tooltip>
  );
}

/** The rail of screens on the left, with the language switch at its foot. */
export function Nav({ page, onPage }: { page: Page; onPage: (page: Page) => void }) {
  const { t, language, setLanguage } = useI18n();
  return (
    <nav className="flex w-[60px] shrink-0 flex-col items-center gap-1.5 pt-2 pb-3">
      {PAGES.map(({ page: target, label, icon: Icon }) => (
        <RailButton key={target} label={t(label)} active={page === target} onClick={() => onPage(target)}>
          <Icon className="size-[18px]" />
        </RailButton>
      ))}
      <div className="mt-auto">
        <RailButton label={t("nav.language")} onClick={() => setLanguage(language === "ru" ? "en" : "ru")}>
          <span className="flex flex-col items-center gap-0.5">
            <Languages className="size-4" />
            <span className="text-[10px] font-semibold uppercase">{language}</span>
          </span>
        </RailButton>
      </div>
    </nav>
  );
}
