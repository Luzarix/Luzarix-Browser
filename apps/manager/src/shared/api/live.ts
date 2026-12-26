/** Live view: a window per running profile with its page drawn natively and the person's input going to the page. */

import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { call } from "./invoke";

export interface Bounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** A tab of a running profile. */
export interface Page {
  id: string;
  url: string;
  title: string;
  active: boolean;
  loading: boolean;
}

/** A dialog a page waits for (`dialog.opened`). */
export interface PageDialog {
  page: string;
  kind: "alert" | "confirm" | "prompt" | "beforeunload" | "login" | "permission" | "insecure_site";
  message: string;
  default_text?: string;
  origin?: string;
}

export interface DialogAnswer {
  accept: boolean;
  text?: string;
  username?: string;
  password?: string;
}

export const liveApi = {
  /** Opens (or brings to the front) the live window of a running profile. */
  open: (id: string, name: string) => call<void>("live_open", { id, name }),
  /** Starts drawing a page of the profile at `bounds`; resolves to the frame size (device pixels). */
  attach: (label: string, id: string, page: string, bounds: Bounds) =>
    call<[number, number]>("live_attach", { label, id, page, bounds }),
  bounds: (label: string, bounds: Bounds) => call<void>("live_bounds", { label, bounds }),
  navigate: (id: string, url: string) => call<void>("live_navigate", { id, url }),
  history: (id: string, step: "back" | "forward" | "reload") => call<void>("live_history", { id, step }),
  pages: (id: string) => call<Page[]>("live_pages", { id }),
  openPage: (id: string) => call<void>("live_page_open", { id }),
  activatePage: (id: string, page: string) => call<void>("live_page_activate", { id, page }),
  closePage: (id: string, page: string) => call<void>("live_page_close", { id, page }),
  /** Saves a picture of the active page into Downloads; resolves to its path. */
  picture: (id: string, file_name: string) => call<string>("live_picture", { id, file_name }),
  answerDialog: (id: string, page: string, answer: DialogAnswer) => call<void>("live_dialog_answer", { id, page, answer }),
  /** A page of this window's profile opened a dialog. */
  dialogOpened: (handler: (dialog: PageDialog) => void): Promise<UnlistenFn> =>
    listen<PageDialog>("live-dialog", (event) => handler(event.payload)),
  /** The pages of this window's profile changed. */
  pagesChanged: (handler: () => void): Promise<UnlistenFn> => listen("live-pages", () => handler()),
};
