import * as React from "react";
import { ArrowLeft, ArrowRight, Camera, Check, RotateCw } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { liveApi, type Page } from "@/shared/api/live";
import { Button } from "@/shared/ui/button";
import { Input } from "@/shared/ui/input";
import { addressOf, pictureName, shownAddress } from "./address";

const SAVED_MS = 4000;

/** Saves a picture of the page into Downloads; the button says so for a moment (the page covers the rest). */
function PictureButton({ id, page }: { id: string; page?: Page }) {
  const { t } = useI18n();
  const [saved, setSaved] = React.useState<string | null>(null);
  React.useEffect(() => {
    if (!saved) return;
    const timer = window.setTimeout(() => setSaved(null), SAVED_MS);
    return () => window.clearTimeout(timer);
  }, [saved]);
  const save = () => void liveApi.picture(id, pictureName(page?.url ?? "", new Date())).then(setSaved, () => setSaved(null));
  const label = saved ? t("live.picture_saved", { path: saved }) : t("live.picture");
  return (
    <>
      {saved && <span role="status" className="max-w-72 truncate text-[12px] text-text-2" title={saved}>{label}</span>}
      <Button variant="ghost" size="icon-sm" data-testid="live-picture" aria-label={label} title={label} onClick={save}>
        {saved ? <Check className="text-success" /> : <Camera />}
      </Button>
    </>
  );
}

/** Page controls: back, forward, reload, the address and a picture of the page. */
export function Toolbar({ id, page }: { id: string; page?: Page }) {
  const { t } = useI18n();
  const [typed, setTyped] = React.useState<string | null>(null);
  const go = () => {
    if (!typed?.trim()) return;
    void liveApi.navigate(id, addressOf(typed));
    setTyped(null);
  };
  const keys = (event: React.KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "Enter") go();
    if (event.key === "Escape") setTyped(null);
  };
  return (
    <div className="flex h-12 shrink-0 items-center gap-1.5 border-b border-line bg-surface-2 px-2.5">
      <Button variant="ghost" size="icon-sm" aria-label={t("live.back")} title={t("live.back")} onClick={() => void liveApi.history(id, "back")}><ArrowLeft /></Button>
      <Button variant="ghost" size="icon-sm" aria-label={t("live.forward")} title={t("live.forward")} onClick={() => void liveApi.history(id, "forward")}><ArrowRight /></Button>
      <Button variant="ghost" size="icon-sm" aria-label={t("live.reload")} title={t("live.reload")} onClick={() => void liveApi.history(id, "reload")}><RotateCw /></Button>
      <Input data-testid="live-address" value={typed ?? shownAddress(page?.url ?? "")} placeholder={t("live.address")} className="mx-1 h-8 flex-1 rounded-full text-[13px]"
        onFocus={(event) => event.target.select()} onChange={(event) => setTyped(event.target.value)} onKeyDown={keys} />
      <PictureButton id={id} page={page} />
    </div>
  );
}
