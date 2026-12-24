import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { useService } from "./use-service";

/** Whether the manager talks to `lbd`: a dot and the service's version, in the title bar. */
export function LinkIndicator({ className }: { className?: string }) {
  const { t } = useI18n();
  const { link, view } = useService();
  const service = view?.hello.service ?? "lbd";
  const text = link === "connected" ? t("link.connected", { service }) : link === "connecting" ? t("link.connecting") : t("link.offline");
  return (
    <span role="status" title={text} className={cn("flex h-6 items-center gap-2 rounded-full border border-white/10 bg-white/[0.045] px-2.5 text-[12px] text-text-2", className)}>
      <span
        className={cn(
          "size-[7px] rounded-full",
          link === "connected" && "bg-success shadow-[0_0_8px_rgba(46,216,167,.8)]",
          link === "connecting" && "animate-pulse-soft bg-warning",
          link === "offline" && "bg-danger",
        )}
      />
      <span className="hidden sm:inline">{link === "connected" ? service : text}</span>
    </span>
  );
}
