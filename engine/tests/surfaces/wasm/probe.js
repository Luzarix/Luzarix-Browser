// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// Row 32: WebAssembly features are the engine's and the host CPU's own (never changed); the runner checks they are
// the same with and without a device model. Each module is the smallest one using a feature: SIMD, relaxed SIMD,
// threads (an atomic load on a shared memory). Relaxed SIMD results show the CPU: `i32x4.relaxed_trunc_f32x4_s` of
// NaN and out-of-range lanes (x86 0x80000000, ARM 0 / saturated) and whether `f32x4.relaxed_madd` is fused (FMA);
// the runner checks they fit the claimed architecture (WU-B2-07).

// (memory (export "m") 1) (func (export "t") ;; lanes of relaxed_trunc_s(NaN, 3e9, -3e9, 1.5) at 0
// (func (export "f") ;; relaxed_madd(a, a, c) at 16, a = 1 + 2^-12, c = -(1 + 2^-11): fused 2^-24, unfused 0
const LUZARIX_RELAXED_MODULE = [
  0, 97, 115, 109, 1, 0, 0, 0, 1, 4, 1, 96, 0, 0, 3, 3, 2, 0, 0, 5, 3, 1, 0, 1, 7, 13, 3, 1, 109, 2, 0, 1,
  116, 0, 0, 1, 102, 0, 1, 10, 97, 2, 29, 0, 65, 0, 253, 12, 0, 0, 192, 127, 94, 208, 50, 79, 94, 208, 50,
  207, 0, 0, 192, 63, 253, 129, 2, 253, 11, 4, 0, 11, 65, 0, 65, 16, 253, 12, 0, 8, 128, 63, 0, 8, 128, 63,
  0, 8, 128, 63, 0, 8, 128, 63, 253, 12, 0, 8, 128, 63, 0, 8, 128, 63, 0, 8, 128, 63, 0, 8, 128, 63, 253,
  12, 0, 16, 128, 191, 0, 16, 128, 191, 0, 16, 128, 191, 0, 16, 128, 191, 253, 133, 2, 253, 11, 4, 0, 11,
];

function luzarixRelaxedResults() {
  const bytes = new Uint8Array(LUZARIX_RELAXED_MODULE);
  if (!WebAssembly.validate(bytes)) {
    return null;
  }
  const {exports} = new WebAssembly.Instance(new WebAssembly.Module(bytes));
  exports.t();
  exports.f();
  const trunc = [...new Uint32Array(exports.m.buffer, 0, 4)].map((lane) => lane.toString(16));
  const fused = new Float32Array(exports.m.buffer, 16, 1)[0] !== 0;
  return {trunc, fused, arch: trunc[0] === '80000000' ? 'x86' : 'arm'};
}

(self.LUZARIX_PROBES ||= {}).wasm = async () => {
  const valid = (bytes) => WebAssembly.validate(new Uint8Array(bytes));
  return {
    simd: valid([0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, 10, 10, 1, 8, 0, 65, 0, 253, 15, 253,
      98, 11]),
    relaxed_simd: valid([0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, 10, 15, 1, 13, 0, 65, 1, 253,
      15, 65, 2, 253, 15, 253, 128, 2, 11]),
    threads: valid([0, 97, 115, 109, 1, 0, 0, 0, 1, 4, 1, 96, 0, 0, 3, 2, 1, 0, 5, 4, 1, 3, 1, 1, 10, 11, 1, 9, 0, 65,
      0, 254, 16, 2, 0, 26, 11]),
    shared_array_buffer: typeof SharedArrayBuffer === 'function',
    relaxed: luzarixRelaxedResults(),
  };
};
