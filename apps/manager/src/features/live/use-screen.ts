import * as React from "react";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { asCommandError } from "@/shared/api/invoke";
import { liveApi, type Bounds } from "@/shared/api/live";
import type { CommandError } from "@/shared/api/types";
import { fitted } from "./address";

function rectOf(element: HTMLElement): Bounds {
  const rect = element.getBoundingClientRect();
  return { x: rect.left, y: rect.top, width: rect.width, height: rect.height };
}

/** Attaches the frames of `page` to `slot` and keeps the native screen on it, in the frame's proportions. */
export function useScreen(id: string, page: string | undefined, slot: React.RefObject<HTMLDivElement | null>): CommandError | null {
  const [error, setError] = React.useState<CommandError | null>(null);
  React.useEffect(() => {
    const element = slot.current;
    if (!element || !page) return;
    const label = getCurrentWebviewWindow().label;
    let frame: [number, number] | null = null;
    let live = true;
    liveApi.attach(label, id, page, rectOf(element)).then(
      (size) => {
        if (!live) return;
        frame = size;
        setError(null);
        void liveApi.bounds(label, fitted(rectOf(element), size));
      },
      (thrown) => {
        if (live) setError(asCommandError(thrown));
      },
    );
    const observer = new ResizeObserver(() => {
      if (frame) void liveApi.bounds(label, fitted(rectOf(element), frame));
    });
    observer.observe(element);
    return () => {
      live = false;
      observer.disconnect();
    };
  }, [id, page, slot]);
  return error;
}
