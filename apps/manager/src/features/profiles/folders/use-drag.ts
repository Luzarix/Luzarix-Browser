import * as React from "react";
import { useLatest } from "@/shared/lib/hooks";
import { dragged } from "./list";

/** How far the pressed pointer goes before a click becomes a drag, CSS pixels. */
const START_PX = 6;

/** Profiles on their way to a folder. */
export interface Drag {
  ids: string[];
  /** The folder under the pointer, empty for "without folder"; null above anything else. */
  over: string | null;
  /** Where the pointer was by then, in the window. */
  at: { x: number; y: number };
}

export interface ProfileDrag {
  drag: Drag | null;
  /** For `onPointerDown` of what holds the rows (`data-id`). */
  begin: (event: React.PointerEvent) => void;
}

/** The row that is dragged by its own surface, not by a button of it. */
function pressedRow(event: React.PointerEvent): string | null {
  const target = event.target as Element;
  if (event.button !== 0 || event.pointerType === "touch" || target.closest("button, input, a, [role=checkbox]")) return null;
  return target.closest("[data-id]")?.getAttribute("data-id") ?? null;
}

function folderAt(x: number, y: number): string | null {
  return document.elementFromPoint(x, y)?.closest("[data-folder]")?.getAttribute("data-folder") ?? null;
}

/** The click that ends a drag selects nothing. */
function swallowClick() {
  const swallow = (event: MouseEvent) => event.stopPropagation();
  window.addEventListener("click", swallow, { capture: true, once: true });
  window.setTimeout(() => window.removeEventListener("click", swallow, { capture: true }), 0);
}

/** Drags the row under the pointer, or all selected ones, onto a folder. It follows the pointer by itself: the window
 * takes the system's own drag and drop for files. */
export function useProfileDrag(selected: ReadonlySet<string>, onDrop: (ids: string[], folder: string | null) => void): ProfileDrag {
  const [drag, setDrag] = React.useState<Drag | null>(null);
  const latest = useLatest({ selected, onDrop });
  const stop = React.useRef<(() => void) | null>(null);
  React.useEffect(() => () => stop.current?.(), []);

  const begin = React.useCallback((event: React.PointerEvent) => {
    const id = pressedRow(event);
    if (id === null) return;
    const { clientX: fromX, clientY: fromY } = event;
    let current: Drag | null = null;
    const listeners = new AbortController();
    const end = (dropped: boolean) => {
      listeners.abort();
      stop.current = null;
      delete document.body.dataset.dragging;
      setDrag(null);
      if (!current) return;
      if (dropped) swallowClick();
      if (dropped && current.over !== null) latest.current.onDrop(current.ids, current.over || null);
    };
    const move = ({ clientX, clientY }: PointerEvent) => {
      if (!current && Math.hypot(clientX - fromX, clientY - fromY) < START_PX) return;
      const over = folderAt(clientX, clientY);
      if (!current || current.over !== over) {
        current = { ids: current?.ids ?? dragged(id, latest.current.selected), over, at: { x: clientX, y: clientY } };
        document.body.dataset.dragging = "";
        setDrag(current);
      }
    };
    const cancel = (key: KeyboardEvent) => {
      if (key.key !== "Escape" || !current) return;
      key.stopPropagation();
      end(false);
      // The button is still down: what its release would click is no choice either.
      window.addEventListener("pointerup", swallowClick, { once: true });
    };
    const { signal } = listeners;
    window.addEventListener("pointermove", move, { signal });
    window.addEventListener("pointerup", () => end(true), { signal });
    window.addEventListener("pointercancel", () => end(false), { signal });
    window.addEventListener("blur", () => end(false), { signal });
    window.addEventListener("keydown", cancel, { signal, capture: true });
    stop.current = () => end(false);
  }, [latest]);
  return { drag, begin };
}
