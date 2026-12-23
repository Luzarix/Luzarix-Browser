import * as React from "react";
import { LinkIndicator } from "@/features/service/link-indicator";
import { ProfilesPage } from "@/features/profiles/profiles-page";
import { ProxiesPage } from "@/features/proxies/proxies-page";
import { ServicePage } from "@/features/service/service-page";
import { SettingsPage } from "@/features/settings/settings-page";
import { WelcomeDialog } from "@/features/welcome/welcome-dialog";
import { subscribe } from "@/shared/api/events";
import { programApi } from "@/shared/api/program";
import { Glow } from "@/shared/ui/glow";
import { Logo } from "@/shared/ui/logo";
import { TitleBar } from "@/shared/ui/title-bar";
import { Nav, type Page } from "./nav";

/** The manager window: title bar, the rail of screens, and the current screen. */
export function Shell() {
  const [page, setPage] = React.useState<Page>("profiles");
  // A transfer file opened with the manager is added on the profile screen.
  React.useEffect(() => subscribe(() => programApi.onFilesOpened(() => setPage("profiles"))), []);
  return (
    <div className="lx-nebula relative flex h-full flex-col overflow-hidden">
      <Glow tint="blue" className="-top-40 -left-32 size-[520px]" />
      <Glow tint="violet" still className="-bottom-48 left-24 size-[420px] opacity-70" />
      <TitleBar className="relative">
        <Logo />
        <span className="text-[13px] font-semibold tracking-tight">
          Luzarix <span className="lx-aurora-text">Browser</span>
        </span>
        <LinkIndicator className="ml-auto pr-2" />
      </TitleBar>
      <div className="relative flex min-h-0 flex-1">
        <Nav page={page} onPage={setPage} />
        <main className="relative min-w-0 flex-1 overflow-hidden rounded-tl-[20px] border-t border-l border-white/[0.06] bg-canvas/60">
          <Glow tint="sky" className="-top-56 right-[-120px] size-[560px]" />
          <Glow tint="cyan" still className="right-[18%] bottom-[-180px] size-[420px]" />
          {/* The profile screen stays mounted: its scroll, filters, selection and running actions survive a visit elsewhere. */}
          <div className={page === "profiles" ? "relative h-full" : "hidden"}>
            <ProfilesPage />
          </div>
          {page === "proxies" && (
            <div className="relative h-full">
              <ProxiesPage />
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
