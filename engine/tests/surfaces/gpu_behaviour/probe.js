// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// Row 34 (first part): what the real GPU produces. The WebGL output of a shaded triangle and the WebGPU adapter are
// the host GPU's own; the runner checks they stay the same with a device model, and that the claimed GPU belongs to
// the host GPU's vendor and architecture.

(() => {
  const VERTEX = 'attribute vec2 p; attribute vec3 c; varying vec3 v; void main() { v = c; gl_Position = vec4(p, 0, 1); }';
  const FRAGMENT = 'precision mediump float; varying vec3 v; void main() { gl_FragColor = vec4(v, 1); }';

  const shader = (gl, type, source) => {
    const object = gl.createShader(type);
    gl.shaderSource(object, source);
    gl.compileShader(object);
    return object;
  };

  const webglOutput = async () => {
    const canvas = self.document ? document.createElement('canvas') : new OffscreenCanvas(64, 64);
    canvas.width = 64;
    canvas.height = 64;
    const gl = canvas.getContext('webgl', {antialias: false, preserveDrawingBuffer: true});
    if (!gl) {
      return null;
    }
    const program = gl.createProgram();
    gl.attachShader(program, shader(gl, gl.VERTEX_SHADER, VERTEX));
    gl.attachShader(program, shader(gl, gl.FRAGMENT_SHADER, FRAGMENT));
    gl.linkProgram(program);
    gl.useProgram(program);
    const data = new Float32Array([-0.9, -0.8, 1, 0, 0, 0.85, -0.7, 0, 1, 0, 0.1, 0.9, 0, 0, 1]);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
    const position = gl.getAttribLocation(program, 'p');
    const colour = gl.getAttribLocation(program, 'c');
    gl.enableVertexAttribArray(position);
    gl.enableVertexAttribArray(colour);
    gl.vertexAttribPointer(position, 2, gl.FLOAT, false, 20, 0);
    gl.vertexAttribPointer(colour, 3, gl.FLOAT, false, 20, 8);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    const pixels = new Uint8Array(64 * 64 * 4);
    gl.readPixels(0, 0, 64, 64, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
    return luzarixHex(pixels);
  };

  const webgpuAdapter = async () => {
    if (!navigator.gpu) {
      return null;
    }
    const adapter = await navigator.gpu.requestAdapter();
    if (!adapter) {
      return null;
    }
    const info = adapter.info;
    return {vendor: info.vendor, architecture: info.architecture, device: info.device, description: info.description};
  };

  (self.LUZARIX_PROBES ||= {}).gpu_behaviour = async () => ({
    webgl_output: await webglOutput(),
    webgpu_adapter: await webgpuAdapter(),
  });
})();
