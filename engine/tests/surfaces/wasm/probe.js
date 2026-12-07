// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// Row 32: WebAssembly features are the engine's and the host CPU's own (never changed); the runner checks they are
// the same with and without a device model. Each module is the smallest one using a feature: SIMD, relaxed SIMD,
// threads (an atomic load on a shared memory).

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
  };
};
