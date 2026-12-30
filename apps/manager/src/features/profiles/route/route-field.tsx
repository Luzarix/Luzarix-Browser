import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import type { ProxyInfo, Route } from "@/shared/api/types";
import { Line } from "@/shared/ui/input";
import { Segmented } from "@/shared/ui/segmented";
import { Select } from "@/shared/ui/select";
import { proxyChoices } from "../proxy-choices";
import { wayOf, type Way } from "./route";
import { TorFields } from "./tor-fields";

interface Props {
  route: Route;
  proxies: ProxyInfo[];
  /** `null`: a proxy is wanted, and none is chosen yet. */
  onChange: (route: Route | null) => void;
}

/** How a profile reaches the internet: directly, through a proxy of the list or through Tor. */
export function RouteField({ route, proxies, onChange }: Props) {
  const { t } = useI18n();
  // "Proxy" chosen while no proxy is: the route changes with the choice of one.
  const [picking, setPicking] = React.useState(false);
  const way = picking ? "proxy" : wayOf(route);
  const ways: { value: Way; label: string }[] = [
    { value: "direct", label: t("route.direct") },
    { value: "proxy", label: t("route.proxy") },
    { value: "tor", label: t("route.tor") },
  ];
  const choices = proxyChoices(proxies, "").slice(1);
  const choose = (next: Way) => {
    if (next === way) return;
    setPicking(next === "proxy");
    onChange(next === "proxy" ? null : next === "tor" ? { tor: {} } : {});
  };
  return (
    <Line label={t("route.title")} hint={way === "tor" ? undefined : t(`route.${way}_hint`)} className="gap-2">
      <Segmented testId="route" value={way} options={ways} onChange={choose} />
      {way === "proxy" && (
        <Select testId="route-proxy" aria-label={t("route.proxy")} value={route.proxy ?? ""} choices={choices} disabled={choices.length === 0}
          placeholder={t(choices.length > 0 ? "create.proxy_choose" : "create.proxy_list_empty")}
          onChange={(proxy) => {
            setPicking(false);
            onChange({ proxy });
          }} />
      )}
      {way === "tor" && <TorFields value={route.tor ?? {}} onChange={(tor) => onChange({ tor })} />}
    </Line>
  );
}
