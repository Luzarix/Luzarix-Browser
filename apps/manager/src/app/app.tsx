import { ServiceProvider } from "@/features/service/use-service";
import { I18nProvider } from "@/i18n/i18n";
import { ConfirmProvider } from "@/shared/ui/confirm-dialog";
import { Toaster } from "@/shared/ui/toaster";
import { TooltipProvider } from "@/shared/ui/tooltip";
import { Shell } from "./shell";

/** The application: language, tooltips, messages, confirmations and the service link around the window. */
export function App() {
  return (
    <I18nProvider>
      <TooltipProvider>
        <Toaster>
          <ConfirmProvider>
            <ServiceProvider>
              <Shell />
            </ServiceProvider>
          </ConfirmProvider>
        </Toaster>
      </TooltipProvider>
    </I18nProvider>
  );
}
