/** The settings of remote access as the form shows them. */

import type { ServiceSettings } from "@/shared/api/types";

type Access = ServiceSettings["remote_access"];

/** Who can reach the service: this computer, whoever reaches one of its addresses, or any of them. */
export type Reach = "computer" | "address" | "all";

export function reachOf(access: Access): Reach {
  if (access.all_interfaces) return "all";
  return access.address === undefined ? "computer" : "address";
}

/** The settings with another reach; an address starts empty and is asked for. */
export function withReach(access: Access, reach: Reach): Access {
  const address = reach === "address" ? (access.address ?? "") : undefined;
  return { ...access, all_interfaces: reach === "all", address };
}

/** Whether the settings can be saved: an address that is asked for must be there. */
export function isComplete(access: Access): boolean {
  return !access.enabled || access.address !== "";
}

/** The origins in a text, each once, without what follows them (`https://panel.example/login`). */
export function parseOrigins(text: string): string[] {
  const origins = text.split(/[\s,]+/).map((part) => /^https?:\/\/[^\s/?#@]+/i.exec(part)?.[0].toLowerCase());
  return [...new Set(origins.filter((origin) => origin !== undefined))];
}
