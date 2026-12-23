import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { Button } from "@/shared/ui/button";
import { Dialog } from "@/shared/ui/dialog";

/** The notice's version: a new point that every user must read (a download from Google) raises it. */
const SEEN_KEY = "luzarix-browser-manager.welcome-seen";
const VERSION = "3";

function seen(): boolean {
  try {
    return window.localStorage.getItem(SEEN_KEY) === VERSION;
  } catch {
    return false;
  }
}

function remember() {
  try {
    window.localStorage.setItem(SEEN_KEY, VERSION);
  } catch {
    // No storage: the notice shows again next time.
  }
}

const POINTS = ["welcome.local", "welcome.lawful", "welcome.engine", "welcome.widevine"] as const;

/** The first-run notice (plan §11.2 item 7): what the program does with data, and the terms of use; shown once. */
export function WelcomeDialog() {
  const { t } = useI18n();
  const [open, setOpen] = React.useState(() => !seen());
  const close = () => {
    remember();
    setOpen(false);
  };
  return (
    <Dialog open={open} onOpenChange={(next) => !next && close()} title={t("welcome.title")} description={t("welcome.description")}
      className="w-[min(560px,92vw)]"
      footer={<Button data-testid="welcome-ok" onClick={close}>{t("welcome.ok")}</Button>}>
      <ul className="flex list-disc flex-col gap-2.5 pl-5 text-[13px] text-text-2">
        {POINTS.map((point) => <li key={point}>{t(point)}</li>)}
      </ul>
    </Dialog>
  );
}
