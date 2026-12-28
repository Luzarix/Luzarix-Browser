import * as React from "react";

const OPEN_MS = 250;
const CLOSE_MS = 250;

/** Whether the details are open: for the time the pointer rests on them, or until they are closed when they were opened by
 * a click or by the window itself (`failures` has grown). */
export function usePeek(failures: number) {
  const [open, setOpen] = React.useState(false);
  const [kept, setKept] = React.useState(false);
  const [told, setTold] = React.useState(failures);
  const timer = React.useRef<number | undefined>(undefined);
  if (failures !== told) {
    setTold(failures);
    setOpen(true);
    setKept(true);
  }
  React.useEffect(() => () => window.clearTimeout(timer.current), []);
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
