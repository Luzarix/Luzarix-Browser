import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { errorText } from "@/shared/lib/error-text";
import { PageDialogBar } from "./page-dialog";
import { PageTabs } from "./page-tabs";
import { Toolbar } from "./toolbar";
import { usePages } from "./use-pages";
import { useScreen } from "./use-screen";

/** The live window of one running profile (`#/live/<id>`): its tabs and page controls above, the active page drawn
 * natively below. */
export function LiveWindow({ id }: { id: string }) {
  const { t } = useI18n();
  const slot = React.useRef<HTMLDivElement>(null);
  const pages = usePages(id);
  const active = pages.find((page) => page.active) ?? pages[0];
  const error = useScreen(id, active?.id, slot);
  return (
    <div className="flex h-full flex-col lx-ground text-foreground">
      <PageTabs id={id} pages={pages} />
      <Toolbar key={active?.id} id={id} page={active} />
      <PageDialogBar id={id} pages={pages} active={active} />
      <div ref={slot} data-testid="live-slot" className="relative min-h-0 flex-1 bg-black">
        {error && <p className="absolute inset-x-0 top-1/3 text-center text-[13px] text-warning">{errorText(t, error) || t("live.failed")}</p>}
      </div>
    </div>
  );
}
