import * as React from "react";
import { Boxes, Compass, HardDrive, Scale } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { Button } from "@/shared/ui/button";
import { Dialog } from "@/shared/ui/dialog";
import { IconPlate, type Hue } from "@/shared/ui/icon-plate";
import { Logo } from "@/shared/ui/logo";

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

const POINTS: { point: string; icon: React.ComponentType; hue: Hue }[] = [
  { point: "welcome.local", icon: HardDrive, hue: "success" },
  { point: "welcome.lawful", icon: Scale, hue: "warning" },
  { point: "welcome.engine", icon: Compass, hue: "brand" },
  { point: "welcome.widevine", icon: Boxes, hue: "violet" },
];

/** The first-run notice (plan §11.2 item 7): what the program does with data, and the terms of use; shown once. */
export function WelcomeDialog() {
  const { t } = useI18n();
  const [open, setOpen] = React.useState(() => !seen());
  const close = () => {
    remember();
    setOpen(false);
  };
  return (
    <Dialog open={open} onOpenChange={(next) => !next && close()} title={t("welcome.title")} description={t("welcome.description")} icon={Logo}
      className="w-[min(600px,92vw)]"
      footer={<Button data-testid="welcome-ok" onClick={close}>{t("welcome.ok")}</Button>}>
      <ul className="flex flex-col gap-4">
        {POINTS.map(({ point, icon: Icon, hue }) => (
          <li key={point} className="flex gap-3.5">
            <IconPlate hue={hue} size="md"><Icon /></IconPlate>
            <div className="flex flex-col gap-0.5">
              <p className="text-[14px] font-semibold">{t(`${point}_title`)}</p>
              <p className="text-[13px] leading-relaxed text-text-2">{t(point)}</p>
            </div>
          </li>
        ))}
      </ul>
    </Dialog>
  );
}
