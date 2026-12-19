// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 13: client rectangles of text (edges between pixels) and of a whole-pixel box, from an element and from a Range
// over the same text, read twice; and what layout made of them (offsetWidth, a box sized to the text). Windows only.

(self.LUZARIX_PROBES ||= {}).client_rects = async () => {
  if (!self.document || !document.body) {
    return null;
  }
  const host = document.createElement('div');
  host.style.cssText = 'position: absolute; left: 10px; top: 10px; font: 17px Arial; white-space: nowrap';
  host.innerHTML = '<span id="lz-text">Luzarix measures text 159</span>' +
      '<div id="lz-box" style="width: 100px; height: 20px"></div>' +
      '<div id="lz-fit" style="width: fit-content">Luzarix measures text 159</div>';
  document.body.appendChild(host);
  const plain = (r) => [r.x, r.y, r.width, r.height];
  const text = host.querySelector('#lz-text');
  const range = document.createRange();
  range.selectNodeContents(text);
  const out = {
    text: plain(text.getBoundingClientRect()),
    text_again: plain(text.getBoundingClientRect()),
    text_rects: [...text.getClientRects()].map(plain),
    range: plain(range.getBoundingClientRect()),
    range_rects: [...range.getClientRects()].map(plain),
    box: plain(host.querySelector('#lz-box').getBoundingClientRect()),
    layout: {offset_width: text.offsetWidth, fit_width: getComputedStyle(host.querySelector('#lz-fit')).width},
  };
  host.remove();
  return out;
};
