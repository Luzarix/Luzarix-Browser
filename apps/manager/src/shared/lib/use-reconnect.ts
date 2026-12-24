import * as React from "react";
import { serviceEvents, subscribe } from "@/shared/api/events";

/** What a page knows of the service: whether it is away, and how to look for it again. */
export interface PageLink {
  offline: boolean;
  onReconnect: () => Promise<void>;
}

/** Reads a list again once the service is back: it may have changed meanwhile. */
export function useReconnect(load: () => Promise<void>) {
  React.useEffect(
    () =>
      subscribe(() =>
        serviceEvents.link((link) => {
          if (link.connected) void load();
        }),
      ),
    [load],
  );
}
