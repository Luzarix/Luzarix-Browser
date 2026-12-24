// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// Row 31: the timers are Chrome's own — the coarsened step of performance.now(), the millisecond step of Date.now(),
// the clamp of nested zero timeouts. A WebGL answer Chrome asks the GPU process for takes some hundred
// microseconds, one from memory less than one: an answer that comes too soon was made up on the way, and pages time that.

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
  const CALLS = 40;
  // Between the two kinds of answers, and where sites draw the line (a hundred answers in a millisecond).
  const FROM_MEMORY_MS = CALLS * 0.01;
  const soonest = (question) => {
    let least = Infinity;
    for (let batch = 0; batch < 3; batch++) {
      const from = performance.now();
      for (let i = 0; i < CALLS; i++) {
        question();
      }
      least = Math.min(least, performance.now() - from);
    }
    return least;
  };
  // The numbers of `kind` that are answered without the GPU process.
  const fromMemory = (kind) => {
    const canvas = self.document ? document.createElement('canvas') : new OffscreenCanvas(16, 16);
    const gl = canvas.getContext(kind);
    if (!gl) {
      return null;
    }
    const names = Object.keys(Object.getPrototypeOf(gl)).filter((name) => typeof gl[name] === 'number');
    const numbers = Object.fromEntries(names.map((name) => [name, gl[name]]));
    const strings = gl.getExtension('WEBGL_debug_renderer_info');
    if (strings) {
      numbers.UNMASKED_VENDOR = strings.UNMASKED_VENDOR_WEBGL;
      numbers.UNMASKED_RENDERER = strings.UNMASKED_RENDERER_WEBGL;
    }
    const answered = Object.keys(numbers).filter((name) => gl.getParameter(numbers[name]) !== null);
    return answered.filter((name) => soonest(() => gl.getParameter(numbers[name])) < FROM_MEMORY_MS);
  };
  const started = performance.now();
  for (let i = 0; i < 12; i++) {
    await new Promise((resolve) => setTimeout(resolve, 0));
  }
  const clamped = performance.now() - started >= 20;
  return {
    now_step_ms: Math.round(smallestStep(() => performance.now()) * 10) / 10,
    date_step_ms: Math.round(smallestStep(() => Date.now())),
    nested_timeouts_clamped: clamped,
    webgl_from_memory: fromMemory('webgl'),
    webgl2_from_memory: fromMemory('webgl2'),
    cross_origin_isolated: self.crossOriginIsolated,
  };
};
