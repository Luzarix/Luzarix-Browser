// What a page reads of the graphics card: WebGL 1/2 parameters, extensions and shader precisions, WebGPU's adapter.
// Used by the collector page (`collector.js`) and by the service, which reads the card of the computer it runs on
// (`lb-service` `own_gpu`, ADR 0017). Declarations only: whoever includes it calls `webgl()` and `webgpu()`.
'use strict';

const WEBGL1 = ['VERSION', 'SHADING_LANGUAGE_VERSION', 'VENDOR', 'RENDERER', 'MAX_TEXTURE_SIZE',
  'MAX_CUBE_MAP_TEXTURE_SIZE', 'MAX_RENDERBUFFER_SIZE', 'MAX_VIEWPORT_DIMS', 'MAX_VERTEX_ATTRIBS',
  'MAX_VERTEX_UNIFORM_VECTORS', 'MAX_VARYING_VECTORS', 'MAX_FRAGMENT_UNIFORM_VECTORS', 'MAX_TEXTURE_IMAGE_UNITS',
  'MAX_VERTEX_TEXTURE_IMAGE_UNITS', 'MAX_COMBINED_TEXTURE_IMAGE_UNITS', 'ALIASED_LINE_WIDTH_RANGE',
  'ALIASED_POINT_SIZE_RANGE', 'RED_BITS', 'GREEN_BITS', 'BLUE_BITS', 'ALPHA_BITS', 'DEPTH_BITS', 'STENCIL_BITS',
  'SUBPIXEL_BITS', 'SAMPLES', 'SAMPLE_BUFFERS'];
const WEBGL2 = WEBGL1.concat(['MAX_3D_TEXTURE_SIZE', 'MAX_ARRAY_TEXTURE_LAYERS', 'MAX_COLOR_ATTACHMENTS',
  'MAX_DRAW_BUFFERS', 'MAX_ELEMENT_INDEX', 'MAX_ELEMENTS_INDICES', 'MAX_ELEMENTS_VERTICES',
  'MAX_FRAGMENT_INPUT_COMPONENTS', 'MAX_FRAGMENT_UNIFORM_BLOCKS', 'MAX_FRAGMENT_UNIFORM_COMPONENTS',
  'MAX_PROGRAM_TEXEL_OFFSET', 'MIN_PROGRAM_TEXEL_OFFSET', 'MAX_SAMPLES', 'MAX_SERVER_WAIT_TIMEOUT',
  'MAX_TEXTURE_LOD_BIAS', 'MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS', 'MAX_TRANSFORM_FEEDBACK_SEPARATE_ATTRIBS',
  'MAX_TRANSFORM_FEEDBACK_SEPARATE_COMPONENTS', 'MAX_UNIFORM_BLOCK_SIZE', 'MAX_UNIFORM_BUFFER_BINDINGS',
  'MAX_VARYING_COMPONENTS', 'MAX_VERTEX_OUTPUT_COMPONENTS', 'MAX_VERTEX_UNIFORM_BLOCKS',
  'MAX_VERTEX_UNIFORM_COMPONENTS', 'MAX_COMBINED_FRAGMENT_UNIFORM_COMPONENTS', 'MAX_COMBINED_UNIFORM_BLOCKS',
  'MAX_COMBINED_VERTEX_UNIFORM_COMPONENTS', 'UNIFORM_BUFFER_OFFSET_ALIGNMENT', 'MAX_CLIENT_WAIT_TIMEOUT_WEBGL']);

function plain(value) {
  if (value === null || value === undefined) return null;
  if (ArrayBuffer.isView(value)) return Array.from(value);
  return value;
}

function webglView(gl, names) {
  const parameters = {};
  for (const name of names) {
    if (gl[name] === undefined) continue;
    const value = plain(gl.getParameter(gl[name]));
    if (gl.getError() === gl.NO_ERROR && value !== null) parameters[name] = value;
  }
  const anisotropy = gl.getExtension('EXT_texture_filter_anisotropic');
  if (anisotropy) parameters.MAX_TEXTURE_MAX_ANISOTROPY_EXT = gl.getParameter(anisotropy.MAX_TEXTURE_MAX_ANISOTROPY_EXT);
  const shader_precision = {};
  for (const shader of ['VERTEX_SHADER', 'FRAGMENT_SHADER']) {
    for (const precision of ['LOW_FLOAT', 'MEDIUM_FLOAT', 'HIGH_FLOAT', 'LOW_INT', 'MEDIUM_INT', 'HIGH_INT']) {
      const format = gl.getShaderPrecisionFormat(gl[shader], gl[precision]);
      shader_precision[`${shader.replace('_SHADER', '')}/${precision}`] = [format.rangeMin, format.rangeMax, format.precision];
    }
  }
  return { parameters, extensions: gl.getSupportedExtensions() || [], shader_precision };
}

function webgl() {
  const gl1 = document.createElement('canvas').getContext('webgl');
  const gl2 = document.createElement('canvas').getContext('webgl2');
  if (!gl1 || !gl2) return null;
  const debug = gl1.getExtension('WEBGL_debug_renderer_info');
  return {
    unmasked_vendor: debug ? gl1.getParameter(debug.UNMASKED_VENDOR_WEBGL) : '',
    unmasked_renderer: debug ? gl1.getParameter(debug.UNMASKED_RENDERER_WEBGL) : '',
    webgl: webglView(gl1, WEBGL1),
    webgl2: webglView(gl2, WEBGL2),
  };
}

async function webgpu() {
  if (!navigator.gpu) return null;
  const adapter = await navigator.gpu.requestAdapter();
  if (!adapter) return null;
  const info = adapter.info || {};
  const limits = {};
  for (const name in adapter.limits) limits[name] = adapter.limits[name];
  return { vendor: info.vendor || '', architecture: info.architecture || '', device: info.device || '',
    description: info.description || '', features: Array.from(adapter.features).sort(), limits };
}
