import { Pin, Puzzle, Trash2 } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ExtensionInfo } from "@/shared/api/extensions";
import { cn } from "@/shared/lib/cn";
import { Button } from "@/shared/ui/button";
import { Switch } from "@/shared/ui/switch";

interface ExtensionRowProps {
  extension: ExtensionInfo;
  busy: boolean;
  onEnable: (enabled: boolean) => void;
  onPin: (pinned: boolean) => void;
  onRemove: () => void;
}

/** One extension of a profile: icon, name, version (or a warning when Chrome's own is off), the toolbar pin, the switch, removing. */
export function ExtensionRow({ extension, busy, onEnable, onPin, onRemove }: ExtensionRowProps) {
  const { t } = useI18n();
  const { name, version, enabled, pinned, icon, in_every_chrome: standard } = extension;
  const missed = standard && !enabled;
  const pin = t(pinned ? "extensions.unpin" : "extensions.pin");
  return (
    <li data-extension={extension.id} className={cn("flex items-center gap-3 px-3.5 py-2.5 text-[13px]", busy && "opacity-60")}>
      <span className="grid size-9 shrink-0 place-items-center rounded-[11px] bg-white/[0.08]">
        {icon ? <img src={icon} alt="" className={cn("size-6 object-contain", !enabled && "opacity-50 grayscale")} /> : <Puzzle className="size-4 text-brand-300" />}
      </span>
      <span className="min-w-0 flex-1">
        <span className={cn("block truncate font-medium", !enabled && "text-text-2")}>{name}</span>
        <span className={cn("block text-[12px]", missed ? "text-warning" : "truncate text-text-3")} title={extension.id}>
          {missed ? t("extensions.standard_off") : t(standard ? "extensions.standard_version" : "extensions.version", { version })}
        </span>
      </span>
      <Button size="icon-sm" variant="ghost" aria-label={pin} title={pin} aria-pressed={pinned} disabled={busy || !enabled} className={cn(pinned && "text-brand-300")} onClick={() => onPin(!pinned)}>
        <Pin className={cn(pinned && "fill-current")} />
      </Button>
      <Button size="icon-sm" variant="ghost" aria-label={t("extensions.remove")} title={t("extensions.remove")} disabled={busy} data-testid="extension-remove" onClick={onRemove}>
        <Trash2 />
      </Button>
      <Switch checked={enabled} disabled={busy} aria-label={t("extensions.enabled", { name })} onCheckedChange={onEnable} />
    </li>
  );
}
