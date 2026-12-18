import * as React from "react";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { ArrowLeft, ArrowRight, RotateCw } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { asCommandError } from "@/shared/api/invoke";
import { liveApi, type Bounds } from "@/shared/api/live";
import type { CommandError } from "@/shared/api/types";
import { errorText } from "@/shared/lib/error-text";
import { Button } from "@/shared/ui/button";
import { Input } from "@/shared/ui/input";
import { addressOf, fitted } from "./address";

function rectOf(element: HTMLElement): Bounds {
  const rect = element.getBoundingClientRect();
  return { x: rect.left, y: rect.top, width: rect.width, height: rect.height };
}

/** Attaches the page's frames to `slot` and keeps the native screen on it, in the frame's proportions. */
function useScreen(id: string, slot: React.RefObject<HTMLDivElement | null>): CommandError | null {
  const [error, setError] = React.useState<CommandError | null>(null);
  React.useEffect(() => {
    const element = slot.current;
    if (!element) return;
    const label = getCurrentWebviewWindow().label;
    let frame: [number, number] | null = null;
    let live = true;
    liveApi.attach(label, id, rectOf(element)).then(
      (size) => {
        frame = size;
        if (live) void liveApi.bounds(label, fitted(rectOf(element), size));
      },
      (thrown) => {
        if (live) setError(asCommandError(thrown));
      },
    );
    const observer = new ResizeObserver(() => {
      if (frame) void liveApi.bounds(label, fitted(rectOf(element), frame));
    });
    observer.observe(element);
    return () => {
      live = false;
      observer.disconnect();
    };
  }, [id, slot]);
  return error;
}

function Toolbar({ id }: { id: string }) {
  const { t } = useI18n();
  const [address, setAddress] = React.useState("");
  const go = () => {
    if (address.trim()) void liveApi.navigate(id, addressOf(address));
  };
  return (
    <div className="flex h-12 shrink-0 items-center gap-1.5 border-b border-white/[0.06] px-3">
      <Button variant="ghost" size="icon-sm" aria-label={t("live.back")} title={t("live.back")} onClick={() => void liveApi.history(id, "back")}><ArrowLeft /></Button>
      <Button variant="ghost" size="icon-sm" aria-label={t("live.forward")} title={t("live.forward")} onClick={() => void liveApi.history(id, "forward")}><ArrowRight /></Button>
      <Button variant="ghost" size="icon-sm" aria-label={t("live.reload")} title={t("live.reload")} onClick={() => void liveApi.history(id, "reload")}><RotateCw /></Button>
      <Input data-testid="live-address" value={address} placeholder={t("live.address")} className="h-8 flex-1 text-[13px]"
        onChange={(event) => setAddress(event.target.value)} onKeyDown={(event) => event.key === "Enter" && go()} />
    </div>
  );
}

/** The live window of one running profile (`#/live/<id>`): page controls above, the page drawn natively below. */
export function LiveWindow({ id }: { id: string }) {
  const { t } = useI18n();
  const slot = React.useRef<HTMLDivElement>(null);
  const error = useScreen(id, slot);
  return (
    <div className="flex h-full flex-col bg-canvas text-foreground">
      <Toolbar id={id} />
      <div ref={slot} data-testid="live-slot" className="relative min-h-0 flex-1 bg-black">
        {error && <p className="absolute inset-x-0 top-1/3 text-center text-[13px] text-warning">{errorText(t, error) || t("live.failed")}</p>}
      </div>
    </div>
  );
}
