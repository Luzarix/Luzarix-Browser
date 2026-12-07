// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 8: the WebGL vendor and renderer strings, WebGL 1 and 2, in windows and workers (OffscreenCanvas).

(self.LUZARIX_PROBES ||= {}).webgl = async () => {
  const out = {};
  for (const kind of ['webgl', 'webgl2']) {
    const canvas = self.document ? document.createElement('canvas') : new OffscreenCanvas(16, 16);
    const gl = canvas.getContext(kind);
    if (!gl) {
      out[kind] = null;
      continue;
    }
    const info = gl.getExtension('WEBGL_debug_renderer_info');
    out[kind] = {
      vendor: gl.getParameter(gl.VENDOR),
      renderer: gl.getParameter(gl.RENDERER),
      unmasked_vendor: info ? gl.getParameter(info.UNMASKED_VENDOR_WEBGL) : null,
      unmasked_renderer: info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : null,
    };
  }
  return out;
};
