// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 12: which fonts a page finds — by measuring text (CSS matching, in windows and workers alike), by local() and
// by document.fonts.check() — and that the fallback for characters still renders.

self.LUZARIX_FONT_FAMILIES = ['Arial', 'Segoe UI', 'Consolas', 'Calibri', 'Courier New', 'Yu Gothic UI', 'MS PGothic',
  'Sitka Text', 'Cascadia Code', 'Cascadia Mono', 'Segoe UI Variable Display', 'Segoe Fluent Icons', 'Arial Narrow'];
self.LUZARIX_LOCAL_FONTS = ['Arial', 'ArialMT', 'Segoe UI', 'Consolas', 'Cascadia Code', 'Cascadia Mono',
  'Segoe Fluent Icons'];

(self.LUZARIX_PROBES ||= {}).fonts = async () => {
  const canvas = new OffscreenCanvas(64, 64);
  const context = canvas.getContext('2d');
  const sample = 'mmmmmmmmmmlli WwQq 0123456789';
  const width = (font, text = sample) => {
    context.font = font;
    return context.measureText(text).width;
  };
  // A family is found when text set in it differs from both generic fallbacks.
  const found = {};
  for (const family of self.LUZARIX_FONT_FAMILIES) {
    found[family] = ['monospace', 'serif', 'sans-serif'].some(
        (generic) => width(`32px "${family}", ${generic}`) !== width(`32px ${generic}`));
  }
  const local = {};
  for (const name of self.LUZARIX_LOCAL_FONTS) {
    try {
      await new FontFace(`luzarix-local-${name}`, `local("${name}")`).load();
      local[name] = true;
    } catch (error) {
      local[name] = false;
    }
  }
  const faces = self.document ? document.fonts : self.fonts;
  const check = {};
  for (const family of ['Arial', 'Cascadia Code', 'Luzarix No Such Font']) {
    check[family] = faces ? faces.check(`12px "${family}"`) : null;
  }
  // Characters no Latin font has: Han, emoji, Devanagari, Thai.
  const fallback = {};
  for (const text of ['漢字', '😀', 'नमस्ते', 'สวัสดี']) {
    fallback[text] = width('32px Arial', text);
  }
  return {found, local, check, fallback, query_local_fonts: typeof self.queryLocalFonts === 'function'};
};
