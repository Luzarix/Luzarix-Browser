// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// Row 31: the timers are Chrome's own — the coarsened step of performance.now(), the millisecond step of Date.now(),
// the clamp of nested zero timeouts.

(self.LUZARIX_PROBES ||= {}).timers = async () => {
  const smallestStep = (now) => {
    let smallest = Infinity;
    let last = now();
    for (const start = performance.now(); performance.now() - start < 30;) {
      const next = now();
      if (next > last) {
        smallest = Math.min(smallest, next - last);
        last = next;
      }
    }
    return smallest;
  };
  const started = performance.now();
  for (let i = 0; i < 12; i++) {
    await new Promise((resolve) => setTimeout(resolve, 0));
  }
  return {
    now_step_ms: Math.round(smallestStep(() => performance.now()) * 10) / 10,
    date_step_ms: Math.round(smallestStep(() => Date.now())),
    nested_timeouts_clamped: performance.now() - started >= 20,
    cross_origin_isolated: self.crossOriginIsolated,
  };
};
