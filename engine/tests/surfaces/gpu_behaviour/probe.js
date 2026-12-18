// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// Row 34: behaviour that follows the reported GPU. The WebGL output of a shaded triangle is the host GPU's own (the
// runner checks it stays the same with a device model); every reported limit is tried one above and at the limit,
// and every extension or WebGPU feature left out of the list is really unavailable.

(() => {
  const VERTEX = 'attribute vec2 p; attribute vec3 c; varying vec3 v; void main() { v = c; gl_Position = vec4(p, 0, 1); }';
  const FRAGMENT = 'precision mediump float; varying vec3 v; void main() { gl_FragColor = vec4(v, 1); }';

  // Extensions and WebGPU features a GPU set may list (the D3D11 and Metal backends).
  const EXTENSIONS = [
    'ANGLE_instanced_arrays', 'EXT_blend_minmax', 'EXT_clip_control', 'EXT_color_buffer_float',
    'EXT_color_buffer_half_float', 'EXT_conservative_depth', 'EXT_depth_clamp', 'EXT_disjoint_timer_query',
    'EXT_disjoint_timer_query_webgl2', 'EXT_float_blend', 'EXT_frag_depth', 'EXT_polygon_offset_clamp',
    'EXT_render_snorm', 'EXT_shader_texture_lod', 'EXT_texture_compression_bptc', 'EXT_texture_compression_rgtc',
    'EXT_texture_filter_anisotropic', 'EXT_texture_mirror_clamp_to_edge', 'EXT_texture_norm16', 'EXT_sRGB',
    'KHR_parallel_shader_compile', 'NV_shader_noperspective_interpolation', 'OES_draw_buffers_indexed',
    'OES_element_index_uint', 'OES_fbo_render_mipmap', 'OES_sample_variables',
    'OES_shader_multisample_interpolation', 'OES_standard_derivatives', 'OES_texture_float',
    'OES_texture_float_linear', 'OES_texture_half_float', 'OES_texture_half_float_linear',
    'OES_vertex_array_object', 'OVR_multiview2', 'WEBGL_blend_func_extended', 'WEBGL_clip_cull_distance',
    'WEBGL_color_buffer_float', 'WEBGL_compressed_texture_astc', 'WEBGL_compressed_texture_etc',
    'WEBGL_compressed_texture_etc1', 'WEBGL_compressed_texture_pvrtc', 'WEBGL_compressed_texture_s3tc',
    'WEBGL_compressed_texture_s3tc_srgb', 'WEBGL_debug_renderer_info', 'WEBGL_debug_shaders',
    'WEBGL_depth_texture', 'WEBGL_draw_buffers', 'WEBGL_lose_context', 'WEBGL_multi_draw', 'WEBGL_polygon_mode',
    'WEBGL_provoking_vertex', 'WEBGL_shader_pixel_local_storage', 'WEBGL_stencil_texturing',
  ];
  const FEATURES = [
    'bgra8unorm-storage', 'clip-distances', 'core-features-and-limits', 'depth-clip-control',
    'depth32float-stencil8', 'dual-source-blending', 'float32-blendable', 'float32-filterable',
    'indirect-first-instance', 'primitive-index', 'rg11b10ufloat-renderable', 'shader-f16', 'subgroups',
    'texture-compression-astc', 'texture-compression-astc-sliced-3d', 'texture-compression-bc',
    'texture-compression-bc-sliced-3d', 'texture-compression-etc2', 'texture-formats-tier1',
    'texture-formats-tier2', 'timestamp-query',
  ];

  const canvasFor = (size) => {
    const canvas = self.document ? document.createElement('canvas') : new OffscreenCanvas(size, size);
    canvas.width = size;
    canvas.height = size;
    return canvas;
  };

  const shader = (gl, type, source) => {
    const object = gl.createShader(type);
    gl.shaderSource(object, source);
    gl.compileShader(object);
    return object;
  };

  const webglOutput = async () => {
    const gl = canvasFor(64).getContext('webgl', {antialias: false, preserveDrawingBuffer: true});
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

  // The GL errors of a call one above a limit and of the same call at the limit.
  const tried = (gl, call, limit) => {
    gl.getError();
    call(limit + 1);
    const over = gl.getError();
    call(limit);
    return [over, gl.getError()];
  };

  const webglLimits = (kind) => {
    const gl = canvasFor(16).getContext(kind);
    if (!gl) {
      return null;
    }
    const limit = (name) => gl.getParameter(gl[name]);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.bindRenderbuffer(gl.RENDERBUFFER, gl.createRenderbuffer());
    const out = {
      texture: tried(gl, (n) => gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, n, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, null),
                     limit('MAX_TEXTURE_SIZE')),
      renderbuffer: tried(gl, (n) => gl.renderbufferStorage(gl.RENDERBUFFER, gl.RGBA4, n, 1),
                          limit('MAX_RENDERBUFFER_SIZE')),
      vertex_attrib: tried(gl, (n) => gl.vertexAttrib1f(n, 0), limit('MAX_VERTEX_ATTRIBS') - 1),
      texture_unit: tried(gl, (n) => gl.activeTexture(gl.TEXTURE0 + n), limit('MAX_COMBINED_TEXTURE_IMAGE_UNITS') - 1),
    };
    if (kind === 'webgl2') {
      gl.bindTexture(gl.TEXTURE_3D, gl.createTexture());
      out.texture_3d = tried(gl, (n) => gl.texImage3D(gl.TEXTURE_3D, 0, gl.RGBA8, n, 1, 1, 0, gl.RGBA,
                                                      gl.UNSIGNED_BYTE, null), limit('MAX_3D_TEXTURE_SIZE'));
      out.samples = tried(gl, (n) => gl.renderbufferStorageMultisample(gl.RENDERBUFFER, n, gl.RGBA8, 1, 1),
                          limit('MAX_SAMPLES'));
    }
    const listed = gl.getSupportedExtensions();
    out.unlisted_available = EXTENSIONS.filter((name) => !listed.includes(name) && gl.getExtension(name) !== null);
    out.listed_missing = listed.filter((name) => gl.getExtension(name) === null);
    if (!listed.includes('EXT_texture_filter_anisotropic')) {
      gl.getError();
      out.hidden_enum = [gl.getParameter(0x84FF), gl.getError()];
    }
    return out;
  };

  // Devices asked for more than a reported limit, and for every feature the adapter does not list.
  const webgpuLimits = async () => {
    const adapter = self.navigator.gpu && await navigator.gpu.requestAdapter();
    if (!adapter) {
      return null;
    }
    const refused = async (descriptor) => {
      try {
        (await adapter.requestDevice(descriptor)).destroy();
        return null;
      } catch (error) {
        return error.name;
      }
    };
    const out = {
      above: await refused({requiredLimits: {maxBufferSize: adapter.limits.maxBufferSize + 1}}),
      below_alignment: await refused({requiredLimits: {
        minUniformBufferOffsetAlignment: adapter.limits.minUniformBufferOffsetAlignment / 2}}),
      hidden_features: {},
    };
    for (const feature of FEATURES.filter((name) => !adapter.features.has(name))) {
      out.hidden_features[feature] = await refused({requiredFeatures: [feature]});
    }
    return out;
  };

  (self.LUZARIX_PROBES ||= {}).gpu_behaviour = async () => ({
    webgl_output: await webglOutput(),
    webgl_limits: webglLimits('webgl'),
    webgl2_limits: webglLimits('webgl2'),
    webgpu_limits: await webgpuLimits(),
  });
})();
