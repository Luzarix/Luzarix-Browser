import * as React from "react";

const GLIDE: KeyframeAnimationOptions = { duration: 120, easing: "cubic-bezier(0.16, 1, 0.3, 1)" };

/** Lets the mark behind the chosen item of a group come over from the item chosen before. The mark is drawn inside the
 * chosen item, so it is always in its place; only the way there is animated, by `transform` alone. Places are measured
 * when the choice changes, never when the group appears: a dialog full of groups opens without waiting for a layout. */
export function useGlide<G extends HTMLElement>(chosen: string) {
  const group = React.useRef<G>(null);
  const mark = React.useRef<HTMLSpanElement>(null);
  const before = React.useRef<HTMLElement | null>(null);
  React.useLayoutEffect(() => {
    const item = mark.current?.parentElement ?? null;
    const last = before.current;
    before.current = item;
    if (!mark.current || !item || !last || last === item || !group.current?.contains(last)) return;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const from = last.getBoundingClientRect();
    const now = item.getBoundingClientRect();
    if (from.width === 0 || now.width === 0) return;
    const way = `translate(${from.left - now.left}px, ${from.top - now.top}px) scale(${from.width / now.width}, ${from.height / now.height})`;
    mark.current.animate([{ transform: way, transformOrigin: "0 0" }, { transform: "none", transformOrigin: "0 0" }], GLIDE);
  }, [chosen]);
  return { group, mark };
}
