/** The service asked for a proxy's exit IP: chosen once, kept by the window and used by every check it starts. */

import * as React from "react";

/** Services that answer with the caller's address as plain text. */
export const CHECK_SERVICES = [
  { name: "ipify.org", url: "https://api.ipify.org/" },
  { name: "Amazon AWS", url: "https://checkip.amazonaws.com/" },
  { name: "icanhazip.com", url: "https://icanhazip.com/" },
  { name: "ifconfig.me", url: "https://ifconfig.me/ip" },
  { name: "ipinfo.io", url: "https://ipinfo.io/ip" },
];

/** No choice: the services of the settings are asked, several at once. */
export const AUTOMATIC = "";

const KEY = "lx.proxy-check-service";

/** The address of a service written by hand, or `null` when it is not one. */
export function serviceUrl(text: string): string | null {
  const written = text.trim();
  const url = URL.parse(written.includes("://") ? written : `https://${written}`);
  return url && /^https?:$/.test(url.protocol) && url.hostname.includes(".") ? url.href : null;
}

/** The service chosen last time. */
export function storedCheckService(): string {
  try {
    return window.localStorage.getItem(KEY) ?? AUTOMATIC;
  } catch {
    return AUTOMATIC;
  }
}

/** The chosen service, and how to choose another. */
export function useCheckService(): [string, (service: string) => void] {
  const [service, setService] = React.useState(storedCheckService);
  const choose = React.useCallback((next: string) => {
    setService(next);
    try {
      window.localStorage.setItem(KEY, next);
    } catch {
      // Without storage the choice lasts until the window closes.
    }
  }, []);
  return [service, choose];
}
