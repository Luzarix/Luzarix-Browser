import * as React from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";

/** The window's own title bar (the window has no system frame) and its buttons. It is dragged by everything in it that is
 * no button ("deep": Tauri otherwise takes only the bare bar, not the logo and the name on it). */
export function TitleBar({ children, className }: { children?: React.ReactNode; className?: string }) {
  const { t } = useI18n();
  const window = getCurrentWindow();
  return (
    <header data-tauri-drag-region="deep" className={cn("flex h-10 shrink-0 items-center gap-3 pr-1 pl-3", className)}>
      <div className="flex min-w-0 flex-1 items-center gap-2.5">
        {children}
      </div>
      <div className="flex items-center">
        <WindowButton label={t("window.minimize")} onClick={() => window.minimize()}>
          <Minus className="size-4" />
        </WindowButton>
        <WindowButton label={t("window.maximize")} onClick={() => window.toggleMaximize()}>
          <Square className="size-3" />
        </WindowButton>
        <WindowButton label={t("window.close")} onClick={() => window.close()} danger>
          <X className="size-4" />
        </WindowButton>
      </div>
    </header>
  );
}

function WindowButton({ label, onClick, danger, children }: { label: string; onClick: () => void; danger?: boolean; children: React.ReactNode }) {
  return (
    <button
      type="button"
      aria-label={label}
      onClick={onClick}
      className={cn(
        "grid h-8 w-10 place-items-center rounded-[10px] text-text-2 outline-none transition-colors duration-100 focus-visible:shadow-glow",
        danger ? "hover:bg-[#d93a49] hover:text-white" : "hover:bg-white/[0.07] hover:text-foreground",
      )}
    >
      {children}
    </button>
  );
}
