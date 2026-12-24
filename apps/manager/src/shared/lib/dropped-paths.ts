import * as React from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { subscribe } from "@/shared/api/events";
import { useLatest } from "./hooks";

/** Calls `onDrop` with the paths of files and folders dropped onto the window; true while something is held over it. */
export function useDroppedPaths(onDrop: (paths: string[]) => void): boolean {
  const [over, setOver] = React.useState(false);
  const latest = useLatest(onDrop);
  React.useEffect(
    () =>
      subscribe(() =>
        getCurrentWebview().onDragDropEvent(({ payload }) => {
          if (payload.type === "enter") setOver(true);
          if (payload.type === "leave" || payload.type === "drop") setOver(false);
          if (payload.type === "drop") latest.current(payload.paths);
        }),
      ),
    [latest],
  );
  return over;
}
