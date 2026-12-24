export interface Soon {
  /** Asks for one more run; asked again before it, nothing changes. */
  ask: () => void;
  cancel: () => void;
}

/** Runs `work` once, `ms` after the first call of many: a stream of calls that never pauses is answered as well. */
export function soon(work: () => void, ms: number): Soon {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const cancel = () => {
    clearTimeout(timer);
    timer = undefined;
  };
  const ask = () => {
    timer ??= setTimeout(() => {
      timer = undefined;
      work();
    }, ms);
  };
  return { ask, cancel };
}
