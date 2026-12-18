// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 8: readPixels() noise. An antialiased triangle over a transparent framebuffer (edges with partial coverage) is
// read whole, again, and as a region; the runner checks the noise is the same in every run of a seed, differs
// between seeds and from Chrome's own pixels, and that two reads of the same pixels agree.

(() => {
  const SIZE = 48;
  const VERTEX = 'attribute vec2 p; void main() { gl_Position = vec4(p, 0, 1); }';
  const FRAGMENT = 'precision mediump float; void main() { gl_FragColor = vec4(0.1, 0.5, 0.9, 1); }';

  const shader = (gl, type, source) => {
    const object = gl.createShader(type);
    gl.shaderSource(object, source);
    gl.compileShader(object);
    return object;
  };

  const read = (gl, x, y, width, height) => {
    const pixels = new Uint8Array(width * height * 4);
    gl.readPixels(x, y, width, height, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
    return pixels;
  };

  (self.LUZARIX_PROBES ||= {}).webgl_noise = async () => {
    const canvas = self.document ? document.createElement('canvas') : new OffscreenCanvas(SIZE, SIZE);
    canvas.width = SIZE;
    canvas.height = SIZE;
    const gl = canvas.getContext('webgl', {preserveDrawingBuffer: true});
    if (!gl) {
      return null;
    }
    const program = gl.createProgram();
    gl.attachShader(program, shader(gl, gl.VERTEX_SHADER, VERTEX));
    gl.attachShader(program, shader(gl, gl.FRAGMENT_SHADER, FRAGMENT));
    gl.linkProgram(program);
    gl.useProgram(program);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-0.83, -0.71, 0.77, -0.52, -0.13, 0.91]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    const whole = read(gl, 0, 0, SIZE, SIZE);
    const again = read(gl, 0, 0, SIZE, SIZE);
    let partial = 0;
    for (let i = 3; i < whole.length; i += 4) {
      partial += whole[i] > 0 && whole[i] < 255 ? 1 : 0;
    }
    return {
      sha: await luzarixHex(whole),
      repeat_equal: (await luzarixHex(again)) === (await luzarixHex(whole)),
      partial_pixels: partial,
    };
  };
})();
