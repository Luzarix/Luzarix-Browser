// Luzarix device collector (lb-collector/1): what a page can read of this device, as a device model part and
// catalogue records (lb-catalog/1). Nothing leaves the page unless the local runner asked for it (?post=<path> on
// the same origin, used only by tools/collector/run.py on 127.0.0.1).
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
const CODECS = ['video/mp4; codecs="avc1.42E01E"', 'video/mp4; codecs="avc1.640028"', 'video/mp4; codecs="hvc1.1.6.L93.B0"',
  'video/mp4; codecs="hev1.1.6.L93.B0"', 'video/mp4; codecs="av01.0.05M.08"', 'video/mp4; codecs="vp09.00.10.08"',
  'video/webm; codecs="vp8"', 'video/webm; codecs="vp9"', 'video/webm; codecs="av1"', 'video/ogg; codecs="theora"',
  'audio/mp4; codecs="mp4a.40.2"', 'audio/mp4; codecs="opus"', 'audio/mp4; codecs="flac"', 'audio/mpeg',
  'audio/webm; codecs="opus"', 'audio/ogg; codecs="vorbis"', 'audio/ogg; codecs="opus"', 'audio/wav; codecs="1"',
  'audio/flac', 'audio/aac', 'video/x-matroska; codecs="avc1"'];
const FONT_CANDIDATES = ['Arial', 'Arial Black', 'Bahnschrift', 'Calibri', 'Cambria', 'Cambria Math', 'Candara',
  'Cascadia Code', 'Cascadia Mono', 'Comic Sans MS', 'Consolas', 'Constantia', 'Corbel', 'Courier New', 'Ebrima',
  'Franklin Gothic Medium', 'Gabriola', 'Gadugi', 'Georgia', 'Impact', 'Ink Free', 'Javanese Text', 'Leelawadee UI',
  'Lucida Console', 'Lucida Sans Unicode', 'Malgun Gothic', 'Microsoft Himalaya', 'Microsoft JhengHei',
  'Microsoft Sans Serif', 'Microsoft YaHei', 'MingLiU-ExtB', 'Mongolian Baiti', 'MS Gothic', 'MV Boli',
  'Myanmar Text', 'Nirmala UI', 'Palatino Linotype', 'Segoe Print', 'Segoe Script', 'Segoe UI', 'Segoe UI Emoji',
  'Segoe UI Historic', 'Segoe UI Symbol', 'Segoe UI Variable', 'SimSun', 'Sitka', 'Sylfaen', 'Symbol', 'Tahoma',
  'Times New Roman', 'Trebuchet MS', 'Verdana', 'Webdings', 'Wingdings', 'Yu Gothic', 'Helvetica', 'Helvetica Neue',
  'Menlo', 'Monaco', 'Avenir', 'Avenir Next', 'Futura', 'Geneva', 'Gill Sans', 'Lucida Grande', 'Optima',
  'SF Pro', 'SF Mono', 'PingFang SC', 'Hiragino Sans', 'Apple Color Emoji', 'Apple SD Gothic Neo', 'Baskerville',
  'Didot', 'American Typewriter', 'Chalkboard SE', 'Marker Felt', 'Noteworthy', 'Papyrus', 'Skia', 'Zapfino'];

const timedOut = [];

/** `promise`, or `fallback` after `ms` (noted in the result: some reads never answer in a windowless browser). */
function within(name, promise, ms, fallback) {
  return Promise.race([
    Promise.resolve(promise).catch(() => fallback),
    new Promise((resolve) => setTimeout(() => { timedOut.push(name); resolve(fallback); }, ms)),
  ]);
}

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

function voices() {
  return new Promise((resolve) => {
    const read = () => speechSynthesis.getVoices().map((v) => ({ name: v.name, lang: v.lang, local_service: v.localService, default: v.default }));
    if (read().length) return resolve(read());
    speechSynthesis.addEventListener('voiceschanged', () => resolve(read()), { once: true });
    setTimeout(() => resolve(read()), 3000);
  });
}

function codecs() {
  const video = document.createElement('video');
  const can_play_type = {};
  const media_source = {};
  for (const type of CODECS) {
    can_play_type[type] = video.canPlayType(type);
    media_source[type] = !!(window.MediaSource && MediaSource.isTypeSupported(type));
  }
  return { can_play_type, media_source };
}

async function keyboard() {
  try {
    const map = await navigator.keyboard.getLayoutMap();
    return Object.fromEntries(Array.from(map.entries()).sort());
  } catch (e) {
    return null;
  }
}

function fonts() {
  const context = document.createElement('canvas').getContext('2d');
  const sample = 'mmmmmmmmmmlli1WQ@#';
  const width = (family) => { context.font = `72px ${family}`; return context.measureText(sample).width; };
  const bases = ['monospace', 'serif', 'sans-serif'].map((b) => [b, width(b)]);
  return FONT_CANDIDATES.filter((family) => bases.some(([base, w]) => width(`"${family}", ${base}`) !== w));
}

async function platform() {
  const data = navigator.userAgentData;
  const high = data ? await data.getHighEntropyValues(['architecture', 'bitness', 'platformVersion', 'model', 'fullVersionList']) : {};
  return { user_agent: navigator.userAgent, platform: navigator.platform, ua_platform: data ? data.platform : '',
    platform_version: high.platformVersion || '', architecture: high.architecture || '', bitness: high.bitness || '',
    full_version_list: high.fullVersionList || [] };
}

function screens() {
  return [{ width: screen.width, height: screen.height, avail_width: screen.availWidth, avail_height: screen.availHeight,
    avail_top: screen.availTop, avail_left: screen.availLeft, dpr: devicePixelRatio, color_depth: screen.colorDepth }];
}

async function collect() {
  const audio = new (window.OfflineAudioContext || window.AudioContext)(2, 1, 44100);
  const live = window.AudioContext ? new AudioContext() : null;
  const result = {
    format: 'lb-collector/1',
    collected_at: new Date().toISOString().slice(0, 10),
    platform: await within('platform', platform(), 3000, {}),
    hardware: { cores: navigator.hardwareConcurrency, device_memory: navigator.deviceMemory || null,
      touch_points: navigator.maxTouchPoints },
    screens: screens(),
    audio: { sample_rate: live ? live.sampleRate : audio.sampleRate, max_channel_count: live ? live.destination.maxChannelCount : 2 },
    languages: navigator.languages,
    timezone: Intl.DateTimeFormat().resolvedOptions().timeZone,
    color_scheme: matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light',
    webgl: webgl(),
    webgpu: await within('webgpu', webgpu(), 8000, null),
    voices: await within('voices', voices(), 5000, []),
    codecs: codecs(),
    keyboard: await within('keyboard', keyboard(), 3000, null),
    fonts: fonts(),
  };
  if (live) live.close();
  result.timed_out = timedOut;
  return result;
}

async function main() {
  const status = document.getElementById('status');
  const result = await collect().catch((e) => ({ error: String(e && e.stack || e) }));
  const text = JSON.stringify(result, null, 1);
  document.getElementById('result').textContent = text;
  status.textContent = result.error ? 'Failed: ' + result.error : 'Done. Save the result and import it in the manager.';
  const save = document.getElementById('save');
  save.disabled = false;
  save.onclick = () => {
    const link = document.createElement('a');
    link.href = URL.createObjectURL(new Blob([text], { type: 'application/json' }));
    link.download = `device-${result.collected_at || 'result'}.json`;
    link.click();
  };
  const post = new URLSearchParams(location.search).get('post');
  if (post && post.startsWith('/') && !post.startsWith('//')) {
    await fetch(post, { method: 'POST', body: text, headers: { 'content-type': 'application/json' } });
  }
}

main();
