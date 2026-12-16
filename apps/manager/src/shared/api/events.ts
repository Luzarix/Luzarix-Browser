/** Events of the service, as the Rust side passes them on (`src-tauri/src/service/events.rs`). */

import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Link, Notice } from "./types";

export const serviceEvents = {
  /** The event connection came or went; on `connected` the lists may have changed meanwhile. */
  link: (handler: (link: Link) => void): Promise<UnlistenFn> =>
    listen<Link>("lbd-link", (event) => handler(event.payload)),
  /** `lba/1` events (`profile.*`, `proxy.*`, `engine.*`) in batches. */
  batch: (handler: (notices: Notice[]) => void): Promise<UnlistenFn> =>
    listen<Notice[]>("lbd-events", (event) => handler(event.payload)),
};

/** Subscribes in an effect: returns the cleanup that also covers a subscription still being set up. */
export function subscribe(start: () => Promise<UnlistenFn>): () => void {
  let stop: UnlistenFn | null = null;
  let ended = false;
  void start().then((unlisten) => {
    if (ended) unlisten();
    else stop = unlisten;
  });
  return () => {
    ended = true;
    stop?.();
  };
}
