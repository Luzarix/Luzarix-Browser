import * as React from "react";
import type { ThumbInfo } from "@/shared/api/thumbs";
import { Feed } from "./feed";

/** The feed of one grid and what its cards show besides pictures. */
export function useThumbs() {
  const [info, setInfo] = React.useState<ReadonlyMap<string, ThumbInfo>>(new Map());
  const [feed] = React.useState(
    () => new Feed((list) => setInfo((old) => new Map([...old, ...list.map((each) => [each.id, each] as const)]))),
  );
  React.useEffect(() => () => feed.stop(), [feed]);
  return { feed, info };
}
