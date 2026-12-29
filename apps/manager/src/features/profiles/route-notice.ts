import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { editorApi } from "@/shared/api/editor";
import { serviceEvents, subscribe } from "@/shared/api/events";
import type { Notice } from "@/shared/api/types";
import { useLatest } from "@/shared/lib/hooks";
import { useToast } from "@/shared/ui/toaster";

/** What the service tells about the route of a profile: it leaves in another country or by another system, does not answer, its place is unknown, Tor is out of reach. */
const TOLD = ["network.exit_moved", "network.exit_system", "network.no_exit", "network.geo_unresolved", "network.tor_unavailable"];

export interface RouteWarning {
  id: string;
  key: string;
  args: Record<string, string>;
}

/** The warnings about routes among these events. */
export function routeWarnings(notices: Notice[]): RouteWarning[] {
  return notices
    .filter(({ method, params }) => method === "profile.warning" && TOLD.includes(String(params.message_key)))
    .map(({ params }) => ({ id: String(params.id), key: String(params.message_key), args: (params.args ?? {}) as Record<string, string> }));
}

/** The arguments with country codes as names in the language of the window. */
export function namedCountries(args: Record<string, string>, language: string): Record<string, string> {
  const names = new Intl.DisplayNames([language], { type: "region" });
  return Object.fromEntries(Object.entries(args).map(([key, value]) => [key, /^[A-Z]{2}$/.test(value) ? (names.of(value) ?? value) : value]));
}

/** The text of a warning: through Tor a silent exit is no proxy's fault, and why Tor is out of reach has words of its own. */
export function textKey({ key, args }: RouteWarning, tor: boolean): string {
  if (key === "network.tor_unavailable") return `${key}.${args.problem ?? "other"}`;
  return key === "network.no_exit" && tor ? "network.no_exit_tor" : key;
}

/** Tells in the corner of the window, on every screen, when the place of a profile's route changed or is not known, or its proxy is silent. */
export function useRouteNotice(): void {
  const { t, language } = useI18n();
  const toast = useToast();
  const latest = useLatest((warning: RouteWarning) => {
    void editorApi.get(warning.id).catch(() => null).then((info) => {
      if (info) toast(t(textKey(warning, info.profile.network.tor !== undefined), { ...namedCountries(warning.args, language), name: info.profile.name }), "error");
    });
  });
  React.useEffect(() => subscribe(() => serviceEvents.batch((notices) => routeWarnings(notices).forEach((warning) => latest.current(warning)))), [latest]);
}
