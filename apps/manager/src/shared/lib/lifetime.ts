export interface Lifetime {
  /** Somebody looks at it: it stays. */
  hold: () => void;
  /** Nobody does any more: it goes after what was left of its time, never at once. */
  release: () => void;
  cancel: () => void;
}

/** The least time something stays after it was let go. */
const AFTER_HOLD_MS = 2000;

/** Calls `onEnd` after `ms`; the time does not run while it is held. */
export function lifetime(ms: number, onEnd: () => void): Lifetime {
  let left = ms;
  let since = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const run = () => {
    since = Date.now();
    timer = setTimeout(onEnd, left);
  };
  const cancel = () => {
    clearTimeout(timer);
    timer = undefined;
  };
  const hold = () => {
    if (timer === undefined) return;
    cancel();
    left = Math.max(AFTER_HOLD_MS, left - (Date.now() - since));
  };
  const release = () => {
    if (timer === undefined) run();
  };
  run();
  return { hold, release, cancel };
}
