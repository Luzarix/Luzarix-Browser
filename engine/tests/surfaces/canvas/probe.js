// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// Row 10: canvas readback. One scene with what differs between machines (antialiased text and curves, blends,
// a gradient) is read back every way a page can: getImageData (twice, and a region), and encoded (convertToBlob;
// toDataURL and toBlob of a <canvas> in windows). The runner decodes the PNGs and compares them with getImageData.

(() => {
  const WIDTH = 200;
  const HEIGHT = 56;

  const draw = (ctx) => {
    ctx.fillStyle = '#f60';
    ctx.fillRect(4, 4, 60, 30);
    ctx.fillStyle = 'rgba(20, 90, 200, 0.6)';
    ctx.beginPath();
    ctx.arc(90, 28, 22, 0, Math.PI * 2);
    ctx.fill();
    ctx.font = '18px Arial';
    ctx.fillStyle = '#123';
    ctx.fillText('Luzarix 158 ✓', 30, 44);
    const gradient = ctx.createLinearGradient(0, 0, WIDTH, 0);
    gradient.addColorStop(0, 'rgba(255, 0, 0, 0.4)');
    gradient.addColorStop(1, 'rgba(0, 255, 0, 0.8)');
    ctx.fillStyle = gradient;
    ctx.fillRect(120, 6, 70, 20);
  };

  // Pixels (indices) where two reads of the same pixels differ. Chrome itself is not exact here: a region read
  // and a whole read unpremultiply half-transparent pixels differently, and an accelerated canvas changes after its
  // first readback (it falls back to the CPU). The runner checks the noise adds no difference of its own.
  const differing = (a, b) => {
    const out = [];
    for (let i = 0; i < a.length; i += 4) {
      if (a[i] !== b[i] || a[i + 1] !== b[i + 1] || a[i + 2] !== b[i + 2] || a[i + 3] !== b[i + 3]) {
        out.push(i / 4);
      }
    }
    return out;
  };

  // The region (50, 10) 40x30 of a whole read.
  const region = (whole) => {
    const out = new Uint8ClampedArray(40 * 30 * 4);
    for (let y = 0; y < 30; y++) {
      const start = (y + 10) * WIDTH * 4 + 50 * 4;
      out.set(whole.subarray(start, start + 40 * 4), y * 40 * 4);
    }
    return out;
  };

  const readBack = async (ctx) => {
    const whole = ctx.getImageData(0, 0, WIDTH, HEIGHT).data;
    const again = ctx.getImageData(0, 0, WIDTH, HEIGHT).data;
    const part = ctx.getImageData(50, 10, 40, 30).data;
    return {
      sha: await luzarixHex(whole),
      repeat_differs: differing(whole, again),
      region_differs: differing(region(whole), part),
      pixels: luzarixBase64(whole),
    };
  };

  const blobBytes = async (blob) => new Uint8Array(await blob.arrayBuffer());

  (self.LUZARIX_PROBES ||= {}).canvas = async () => {
    const offscreen = new OffscreenCanvas(WIDTH, HEIGHT);
    const offscreenContext = offscreen.getContext('2d');
    draw(offscreenContext);
    const result = {offscreen: await readBack(offscreenContext)};
    const png = await blobBytes(await offscreen.convertToBlob({type: 'image/png'}));
    const pngAgain = await blobBytes(await offscreen.convertToBlob({type: 'image/png'}));
    result.offscreen.png = luzarixBase64(png);
    result.offscreen.png_repeat_equal = (await luzarixHex(png)) === (await luzarixHex(pngAgain));
    if (self.document) {
      const element = document.createElement('canvas');
      element.width = WIDTH;
      element.height = HEIGHT;
      const elementContext = element.getContext('2d');
      draw(elementContext);
      result.element = await readBack(elementContext);
      result.element.png = element.toDataURL('image/png').split(',')[1];
      const blob = await new Promise((done) => element.toBlob(done, 'image/png'));
      result.element.blob_equals_data_url = luzarixBase64(await blobBytes(blob)) === result.element.png;
    }
    return result;
  };
})();
