import * as React from "react";
import { useLatest } from "@/shared/lib/hooks";

const OPEN_MS = 250;
const CLOSE_MS = 250;

/** Whether the details are open: for the time the pointer rests on them, or until they are closed when they were opened by
 * a click or by the window itself (`failures` has grown). `within`: whether something belongs to the pill or its details. */
export function usePeek(failures: number, within: (target: Element) => boolean) {
  const [open, setOpen] = React.useState(false);
  const [kept, setKept] = React.useState(false);
  const [told, setTold] = React.useState(failures);
  const timer = React.useRef<number | undefined>(undefined);
  if (failures !== told) {
    setTold(failures);
    setOpen(true);
    setKept(true);
  }
  const inside = useLatest(within);
  React.useEffect(() => () => window.clearTimeout(timer.current), []);
  // The details get no "leave" when the button under the pointer goes away and they shrink from under it, so the page is
  // asked what the pointer is above.
  React.useEffect(() => {
    if (!open || kept) return;
    let leaving: number | undefined;
    const follow = ({ target }: PointerEvent) => {
      if (target instanceof Element && inside.current(target)) {
        window.clearTimeout(leaving);
        leaving = undefined;
      } else leaving ??= window.setTimeout(() => setOpen(false), CLOSE_MS);
    };
    document.addEventListener("pointerover", follow);
    return () => {
      document.removeEventListener("pointerover", follow);
      window.clearTimeout(leaving);
    };
  }, [open, kept, inside]);
  const soon = (next: boolean) => {
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setOpen(next), next ? OPEN_MS : CLOSE_MS);
  };
  const change = (next: boolean) => {
    window.clearTimeout(timer.current);
    setOpen(next);
    setKept(next);
  };
  return {
    open,
    change,
    /** A click keeps open what the pointer has opened, and closes what is kept. */
    press: () => change(!kept),
    pointer: { onPointerEnter: () => soon(true), onPointerLeave: () => !kept && soon(false) },
  };
}
