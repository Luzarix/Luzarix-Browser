import * as React from "react";
import { serviceEvents, subscribe } from "@/shared/api/events";
import { useLatest } from "@/shared/lib/hooks";
import type { Notice } from "@/shared/api/types";

/** Whether the extensions of profile `id` may be others after these events: they changed, or it started or stopped. */
export function changesExtensions(notices: Notice[], id: string): boolean {
  return notices.some(({ method, params }) =>
    method === "extensions.changed" ? params.profile === id : method === "profile.state" && params.id === id && params.status !== "starting");
}

/** Calls `onChange` after changes of the extensions of profile `id`, made here, by another program or in its window. */
export function useExtensionChanges(id: string | null, onChange: () => void) {
  const latest = useLatest(onChange);
  React.useEffect(() => {
    if (!id) return;
    return subscribe(() => serviceEvents.batch((notices) => {
      if (changesExtensions(notices, id)) latest.current();
    }));
  }, [id, latest]);
}
