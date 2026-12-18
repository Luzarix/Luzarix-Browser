/** Live view: a window per running profile with its page drawn natively and the person's input going to the page. */

import { call } from "./invoke";

export interface Bounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export const liveApi = {
  /** Opens (or brings to the front) the live window of a running profile. */
  open: (id: string, name: string) => call<void>("live_open", { id, name }),
  /** Starts drawing the profile's active page at `bounds`; resolves to the frame size (device pixels). */
  attach: (label: string, id: string, bounds: Bounds) => call<[number, number]>("live_attach", { label, id, bounds }),
  bounds: (label: string, bounds: Bounds) => call<void>("live_bounds", { label, bounds }),
  navigate: (id: string, url: string) => call<void>("live_navigate", { id, url }),
  history: (id: string, step: "back" | "forward" | "reload") => call<void>("live_history", { id, step }),
};
