import * as React from "react";
import { Popover as Primitive } from "radix-ui";
import { useI18n } from "@/i18n/i18n";
import { useEngineInstall } from "@/shared/lib/use-engine-install";
import { useProgram } from "@/shared/lib/use-program";
import { onMessage } from "@/shared/ui/toaster";
import { Details } from "./details";
import { Pill } from "./pill";
import { standing } from "./standing";
import { usePeek } from "./use-peek";

/** How long the window is glad about an engine that arrived. */
const FRESH_MS = 8000;

/** Whether an engine has arrived a moment ago. */
function useFresh(arrived: boolean): boolean {
  const [passed, setPassed] = React.useState(false);
  const [before, setBefore] = React.useState(arrived);
  if (arrived !== before) {
    setBefore(arrived);
    setPassed(false);
  }
  React.useEffect(() => {
    if (!arrived) return;
    const timer = window.setTimeout(() => setPassed(true), FRESH_MS);
    return () => window.clearTimeout(timer);
  }, [arrived]);
  return arrived && !passed;
}

const ofIndicator = (target: Element) => target.closest("[data-testid=downloads], [data-testid=downloads-details]") !== null;

/** The engine and the program's updates, on every screen: a pill in the title bar, and its details under the pointer or by
 * a click. A failure somebody waits for opens them by itself. `engines`: the installed ones, newest first. */
export function DownloadsIndicator({ engines, className }: { engines: string[]; className?: string }) {
  const { t } = useI18n();
  const view = useEngineInstall();
  const { view: program } = useProgram();
  const now = standing(view, program?.update, useFresh(view.arrived), engines);
  const peek = usePeek(view.failures, ofIndicator);
  const pill = React.useRef<HTMLButtonElement>(null);
  if (!now) return null;
  return (
    <Primitive.Root open={peek.open} onOpenChange={peek.change}>
      <Primitive.Anchor asChild>
        <Pill ref={pill} standing={now} className={className} aria-haspopup="dialog" aria-expanded={peek.open} onClick={peek.press} {...peek.pointer} />
      </Primitive.Anchor>
      <Primitive.Portal>
        <Primitive.Content aria-label={t("downloads.title")} align="end" sideOffset={8} collisionPadding={10} {...peek.pointer}
          onOpenAutoFocus={(event) => {
            event.preventDefault();
            if (document.activeElement === pill.current) (event.currentTarget as HTMLElement).focus();
          }}
          onCloseAutoFocus={(event) => {
            event.preventDefault();
            if (document.activeElement === document.body) pill.current?.focus();
          }}
          onInteractOutside={(event) => {
            const { target } = event.detail.originalEvent;
            if (onMessage(target) || (target instanceof Element && target.closest("[data-testid=downloads]"))) event.preventDefault();
          }}
          className="lx-popover z-[65] w-[340px] origin-(--radix-popover-content-transform-origin) animate-pop focus:outline-none">
          <Details engines={engines} program={program} />
        </Primitive.Content>
      </Primitive.Portal>
    </Primitive.Root>
  );
}
