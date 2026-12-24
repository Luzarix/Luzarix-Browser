import * as React from "react";

const GLIDE: KeyframeAnimationOptions = { duration: 120, easing: "cubic-bezier(0.16, 1, 0.3, 1)" };

interface Place {
  left: number;
  top: number;
  width: number;
  height: number;
}

/** Where `mark` stands within its group; null while the group is hidden. */
function placeOf(mark: HTMLElement, group: HTMLElement): Place | null {
  const at = mark.getBoundingClientRect();
  if (at.width === 0) return null;
  const from = group.getBoundingClientRect();
  return { left: at.left - from.left, top: at.top - from.top, width: at.width, height: at.height };
}

/** Lets the mark behind the chosen item of a group come over from the item chosen before. The mark is drawn inside the
 * chosen item, so it is always in its place; only the way there is animated, by `transform` alone. */
export function useGlide<G extends HTMLElement>(chosen: string) {
  const group = React.useRef<G>(null);
  const mark = React.useRef<HTMLSpanElement>(null);
  const before = React.useRef<Place | null>(null);
  React.useLayoutEffect(() => {
    if (!group.current || !mark.current) return;
    const now = placeOf(mark.current, group.current);
    const from = before.current;
    before.current = now;
    if (!now || !from || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const way = `translate(${from.left - now.left}px, ${from.top - now.top}px) scale(${from.width / now.width}, ${from.height / now.height})`;
    mark.current.animate([{ transform: way, transformOrigin: "0 0" }, { transform: "none", transformOrigin: "0 0" }], GLIDE);
  }, [chosen]);
  return { group, mark };
}
