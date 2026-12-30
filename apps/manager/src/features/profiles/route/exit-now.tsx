import * as React from "react";
import { RefreshCw } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { Button } from "@/shared/ui/button";
import { Flag } from "@/shared/ui/flag";
import type { Editor } from "../editor/use-editor";
import { useChangeExit } from "./use-change-exit";

/** Where a running profile leaves the Tor network, and a button for another address. */
export function ExitNow({ editor }: { editor: Editor }) {
  const { t } = useI18n();
  const change = useChangeExit();
  const [busy, setBusy] = React.useState(false);
  const { info, reread } = editor;
  // The route of the run, not the one chosen in the draft.
  if (info?.status !== "running" || !info.profile.network.tor) return null;
  const { id } = info.profile;
  const exit = info.state.resolved?.exit;
  const place = exit && [exit.ips[0], exit.country, exit.city].filter(Boolean).join(" · ");
  const submit = async () => {
    setBusy(true);
    if (await change([id])) await reread();
    setBusy(false);
  };
  return (
    <div data-testid="exit-now" className="lx-group flex items-center gap-3 px-4 py-2.5">
      {exit && <Flag country={exit.country} className="text-[16px]" />}
      <span className="min-w-0 flex-1 truncate text-[13px] tabular-nums">{place ?? t("tor.exit_unknown")}</span>
      <Button size="sm" variant="secondary" data-testid="change-exit" title={t("tor.change_hint")} disabled={busy} onClick={() => void submit()}>
        <RefreshCw className={cn(busy && "animate-spin-slow")} />{t("action.change_exit")}
      </Button>
    </div>
  );
}
