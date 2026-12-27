// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 8: what WebGL 1 and 2 report of the GPU, in windows and workers (OffscreenCanvas): the vendor and renderer
// strings, every limit a GPU set may claim, the extensions, the shader precisions, the sample counts of renderbuffers
// and the context attributes.

(() => {
  // The limits of the catalogue's GPU sets (lb-catalog gpu_sets), by their WebGL names.
  const LIMITS = [
    'ALIASED_LINE_WIDTH_RANGE', 'ALIASED_POINT_SIZE_RANGE', 'MAX_3D_TEXTURE_SIZE', 'MAX_ARRAY_TEXTURE_LAYERS',
    'MAX_COLOR_ATTACHMENTS', 'MAX_COMBINED_FRAGMENT_UNIFORM_COMPONENTS', 'MAX_COMBINED_TEXTURE_IMAGE_UNITS',
    'MAX_COMBINED_UNIFORM_BLOCKS', 'MAX_COMBINED_VERTEX_UNIFORM_COMPONENTS', 'MAX_CUBE_MAP_TEXTURE_SIZE',
    'MAX_DRAW_BUFFERS', 'MAX_ELEMENTS_INDICES', 'MAX_ELEMENTS_VERTICES', 'MAX_ELEMENT_INDEX',
    'MAX_FRAGMENT_INPUT_COMPONENTS', 'MAX_FRAGMENT_UNIFORM_BLOCKS', 'MAX_FRAGMENT_UNIFORM_COMPONENTS',
    'MAX_FRAGMENT_UNIFORM_VECTORS', 'MAX_PROGRAM_TEXEL_OFFSET', 'MAX_RENDERBUFFER_SIZE', 'MAX_SAMPLES',
    'MAX_SERVER_WAIT_TIMEOUT', 'MAX_TEXTURE_IMAGE_UNITS', 'MAX_TEXTURE_LOD_BIAS', 'MAX_TEXTURE_SIZE',
    'MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS', 'MAX_TRANSFORM_FEEDBACK_SEPARATE_ATTRIBS',
    'MAX_TRANSFORM_FEEDBACK_SEPARATE_COMPONENTS', 'MAX_UNIFORM_BLOCK_SIZE', 'MAX_UNIFORM_BUFFER_BINDINGS',
    'MAX_VARYING_COMPONENTS', 'MAX_VARYING_VECTORS', 'MAX_VERTEX_ATTRIBS', 'MAX_VERTEX_OUTPUT_COMPONENTS',
    'MAX_VERTEX_TEXTURE_IMAGE_UNITS', 'MAX_VERTEX_UNIFORM_BLOCKS', 'MAX_VERTEX_UNIFORM_COMPONENTS',
    'MAX_VERTEX_UNIFORM_VECTORS', 'MAX_VIEWPORT_DIMS', 'MIN_PROGRAM_TEXEL_OFFSET', 'SUBPIXEL_BITS',
    'UNIFORM_BUFFER_OFFSET_ALIGNMENT', 'RED_BITS', 'ALPHA_BITS', 'DEPTH_BITS', 'STENCIL_BITS', 'SAMPLES',
    'SAMPLE_BUFFERS', 'VERSION', 'SHADING_LANGUAGE_VERSION', 'VENDOR', 'RENDERER',
  ];
  const SHADERS = ['VERTEX', 'FRAGMENT'];
  const PRECISIONS = ['LOW_FLOAT', 'MEDIUM_FLOAT', 'HIGH_FLOAT', 'LOW_INT', 'MEDIUM_INT', 'HIGH_INT'];

  const plain = (value) => (ArrayBuffer.isView(value) ? Array.from(value) : value);

  const parameters = (gl) => {
    const out = {};
    for (const name of LIMITS) {
      if (typeof gl[name] === 'number') {
        out[name] = plain(gl.getParameter(gl[name]));
      }
    }
    const anisotropic = gl.getExtension('EXT_texture_filter_anisotropic');
    if (anisotropic) {
      out.MAX_TEXTURE_MAX_ANISOTROPY_EXT = gl.getParameter(anisotropic.MAX_TEXTURE_MAX_ANISOTROPY_EXT);
    }
    return out;
  };

  const precisions = (gl) => {
    const out = {};
    for (const shader of SHADERS) {
      for (const precision of PRECISIONS) {
        const format = gl.getShaderPrecisionFormat(gl[`${shader}_SHADER`], gl[precision]);
        out[`${shader}/${precision}`] = [format.rangeMin, format.rangeMax, format.precision];
      }
    }
    return out;
  };

  // How many samples a renderbuffer of a format can have; WebGL 2 alone tells.
  const FORMATS = ['RGBA8', 'RGB8', 'RGB565', 'DEPTH_COMPONENT24', 'DEPTH24_STENCIL8'];
  const samples = (gl) => (gl.getInternalformatParameter ? Object.fromEntries(FORMATS.map((name) =>
    [name, plain(gl.getInternalformatParameter(gl.RENDERBUFFER, gl[name], gl.SAMPLES))])) : {});

  (self.LUZARIX_PROBES ||= {}).webgl = async () => {
    const out = {};
    for (const kind of ['webgl', 'webgl2']) {
      const canvas = self.document ? document.createElement('canvas') : new OffscreenCanvas(16, 16);
      const gl = canvas.getContext(kind);
      if (!gl) {
        out[kind] = null;
        continue;
      }
      const extensions = gl.getSupportedExtensions();
      const info = gl.getExtension('WEBGL_debug_renderer_info');
      out[kind] = {
        vendor: gl.getParameter(gl.VENDOR),
        renderer: gl.getParameter(gl.RENDERER),
        unmasked_vendor: info ? gl.getParameter(info.UNMASKED_VENDOR_WEBGL) : null,
        unmasked_renderer: info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : null,
        extensions,
        parameters: parameters(gl),
        precisions: precisions(gl),
        samples: samples(gl),
        attributes: gl.getContextAttributes(),
      };
    }
    return out;
  };
})();
