import * as React from "react";

/** What opened a menu that hangs on an anchor of its own: the button, or the row, that had the focus then. */
const behindAnchors = new WeakMap<Element, Element>();

/** The control in focus. A menu is gone by the time the focus has to go back: what opened the menu stands for it. */
function controlInFocus(): HTMLElement | null {
  let at = document.activeElement;
  for (let menu = at?.closest("[role=menu]"); menu; menu = at?.closest("[role=menu]")) {
    const trigger = document.getElementById(menu.getAttribute("aria-labelledby") ?? "");
    at = trigger && (behindAnchors.get(trigger) ?? trigger);
  }
  return at instanceof HTMLElement ? at : null;
}

/** Gives the focus back, unless something else has taken it meanwhile. */
function giveBack(event: Event, opener: Element | null | undefined) {
  event.preventDefault();
  const idle = !document.activeElement || document.activeElement === document.body;
  if (idle && opener instanceof HTMLElement) opener.focus({ preventScroll: true });
}

/** For a menu at an anchor: the ref of the anchor, and what to do with the focus when the menu closes. */
export function useMenuOpener(open: boolean) {
  const anchor = React.useRef<HTMLSpanElement>(null);
  React.useLayoutEffect(() => {
    if (open && anchor.current && document.activeElement) behindAnchors.set(anchor.current, document.activeElement);
  }, [open]);
  const refocus = (event: Event) => giveBack(event, anchor.current && behindAnchors.get(anchor.current));
  return [anchor, refocus] as const;
}

/** For a dialog opened from anywhere: what to do with the focus when it closes. */
export function useDialogOpener(open: boolean) {
  const [shown, setShown] = React.useState(false);
  const [opener, setOpener] = React.useState<HTMLElement | null>(null);
  // While the dialog is being drawn: a field of it with `autoFocus` has the focus before any effect runs.
  if (open !== shown) {
    setShown(open);
    if (open) setOpener(controlInFocus());
  }
  return (event: Event) => giveBack(event, opener);
}
