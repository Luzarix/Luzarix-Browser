import { LiveWindow } from "@/features/live/live-window";
import { ServiceProvider } from "@/features/service/use-service";
import { I18nProvider } from "@/i18n/i18n";
import { EngineInstallProvider } from "@/shared/lib/use-engine-install";
import { TorProvider } from "@/shared/lib/use-tor";
import { ConfirmProvider } from "@/shared/ui/confirm-dialog";
import { Toaster } from "@/shared/ui/toaster";
import { TooltipProvider } from "@/shared/ui/tooltip";
import { Shell } from "./shell";

/** The profile a live window shows (`#/live/<id>`), or null in the main window. */
function liveProfile(): string | null {
  return /^#\/live\/([\w-]+)$/.exec(window.location.hash)?.[1] ?? null;
}

/** The application: language, tooltips, messages, confirmations and the service link around the window; a live window
 * shows one profile's page. */
export function App() {
  const live = liveProfile();
  if (live) {
    return (
      <I18nProvider>
        <TooltipProvider>
          <LiveWindow id={live} />
        </TooltipProvider>
      </I18nProvider>
    );
  }
  return (
    <I18nProvider>
      <TooltipProvider>
        <Toaster>
          <ConfirmProvider>
            <ServiceProvider>
              <EngineInstallProvider>
                <TorProvider>
                  <Shell />
                </TorProvider>
              </EngineInstallProvider>
            </ServiceProvider>
          </ConfirmProvider>
        </Toaster>
      </TooltipProvider>
    </I18nProvider>
  );
}
