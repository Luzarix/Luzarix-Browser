// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// Row 33: the bits of Math.* results and of number formatting are V8's own (its bundled libm; Math.tanh uses the
// host's libm since Chrome 148): never changed, the runner checks they are the same with and without a device model
// and in every context. A cross-OS model would need them to follow the claimed OS (stage E).

(self.LUZARIX_PROBES ||= {}).math = async () => {
  const bits = (value) => {
    const view = new DataView(new ArrayBuffer(8));
    view.setFloat64(0, value);
    return view.getBigUint64(0).toString(16);
  };
  const cases = {
    sin: Math.sin(1e10), cos: Math.cos(1e10), tan: Math.tan(-1e300), exp: Math.exp(100), expm1: Math.expm1(1e-5),
    log1p: Math.log1p(1e-5), log10: Math.log10(7), sinh: Math.sinh(1), cosh: Math.cosh(1), tanh: Math.tanh(0.5),
    asinh: Math.asinh(1), acosh: Math.acosh(1e300), atanh: Math.atanh(0.5), cbrt: Math.cbrt(3),
    pow: Math.pow(Math.PI, -100), atan2: Math.atan2(1, 3), hypot: Math.hypot(3e-160, 4e-160),
  };
  const results = Object.fromEntries(Object.entries(cases).map(([name, value]) => [name, bits(value)]));
  results.format = [(0.1 + 0.2).toString(), (123.456).toExponential(20), (1 / 3).toFixed(20),
    Number.MAX_VALUE.toString(36).slice(0, 24), (2 ** 70).toLocaleString('en-US')];
  return results;
};
