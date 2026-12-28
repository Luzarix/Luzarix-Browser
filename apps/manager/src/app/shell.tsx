import * as React from "react";
import { DownloadsIndicator } from "@/features/downloads/downloads-indicator";
import { LinkIndicator } from "@/features/service/link-indicator";
import { ProfilesPage } from "@/features/profiles/profiles-page";
import { useRouteNotice } from "@/features/profiles/route-notice";
import { ProxiesPage } from "@/features/proxies/proxies-page";
import { ServicePage } from "@/features/service/service-page";
import { useService } from "@/features/service/use-service";
import { SettingsPage } from "@/features/settings/settings-page";
import { WelcomeDialog } from "@/features/welcome/welcome-dialog";
import { subscribe } from "@/shared/api/events";
import { programApi } from "@/shared/api/program";
import { Logo } from "@/shared/ui/logo";
import { TitleBar } from "@/shared/ui/title-bar";
import { Nav, PAGE_HUES, type Page } from "./nav";

const NO_ENGINES: string[] = [];

/** The manager window: title bar, the sidebar, and the current screen on its sheet. */
export function Shell() {
  const [page, setPage] = React.useState<Page>("profiles");
  const service = useService();
  const offline = service.link === "offline";
  useRouteNotice();
  // A transfer file opened with the manager is added on the profile screen.
  React.useEffect(() => subscribe(() => programApi.onFilesOpened(() => setPage("profiles"))), []);
  return (
    <div className="lx-ground relative flex h-full flex-col overflow-clip">
      <TitleBar className="relative">
        <Logo />
        <span className="text-[14px] font-semibold tracking-[-0.02em]">
          Luzarix <span className="lx-aurora-text">Browser</span>
        </span>
        <div className="mr-2 ml-auto flex items-center gap-2">
          <DownloadsIndicator engines={service.view?.status.engines ?? NO_ENGINES} />
          <LinkIndicator />
        </div>
      </TitleBar>
      <div className="relative flex min-h-0 flex-1">
        <Nav page={page} onPage={setPage} />
        <main data-hue={PAGE_HUES[page]} className="lx-sheet mr-2 mb-2 min-w-0 flex-1 overflow-clip rounded-[20px]">
          {/* The profile screen stays mounted: its scroll, filters, selection and running actions survive a visit elsewhere. */}
          <div className={page === "profiles" ? "relative h-full" : "hidden"}>
            <ProfilesPage offline={offline} onReconnect={service.reload} />
          </div>
          {page === "proxies" && (
            <div className="relative h-full">
              <ProxiesPage offline={offline} onReconnect={service.reload} />
            </div>
          )}
          {page === "settings" && (
            <div className="relative h-full">
              <SettingsPage />
            </div>
          )}
          {page === "service" && (
            <div className="relative h-full">
              <ServicePage />
            </div>
          )}
        </main>
      </div>
      <WelcomeDialog />
    </div>
  );
}
