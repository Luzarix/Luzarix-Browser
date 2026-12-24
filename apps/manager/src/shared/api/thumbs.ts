/** Thumbnails of running profiles: which cards are on screen, and the newest picture of one. */

import { call } from "./invoke";

export interface ThumbInfo {
  id: string;
  title: string;
  url: string;
  /** The delivery the pictures come from; a new one starts its picture count again. */
  feed: string | null;
}

export const thumbsApi = {
  /** Keeps pictures coming for these profiles only; an empty list releases everything. */
  show: (ids: string[]) => call<ThumbInfo[]>("thumbs_show", { ids }),
  /** Bytes of the newest picture, empty when there is none newer than `seen`. */
  picture: (id: string, seen: number) => call<ArrayBuffer>("thumb_picture", { id, seen }),
};
