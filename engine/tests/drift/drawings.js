// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// What Chrome draws and computes: text in many fonts, shapes, the mathematics of the graphics card, sound, encoded
// pictures and film, the offer of a call. On one computer two browsers of a version give the same, bit by bit.

(self.LUZARIX_PROBES ||= {}).drawings = async (context) => {
  if (!['main', 'dedicated'].includes(context)) {
    return null;
  }
  const said = (error) => `${error.name}: ${error.message}`;
  const all = async (parts) => {
    const out = {};
    for (const [name, make] of Object.entries(parts)) out[name] = await Promise.resolve().then(make).catch(said);
    return out;
  };
  const surface = (width, height) => {
    const canvas = new OffscreenCanvas(width, height);
    return [canvas, canvas.getContext('2d')];
  };
  const hash = (draw, width = 240, height = 60) => async () => {
    const [, paint] = surface(width, height);
    draw(paint);
    return self.luzarixHex(paint.getImageData(0, 0, width, height).data);
  };
  const FONTS = ['serif', 'sans-serif', 'monospace', 'cursive', 'fantasy', 'system-ui', 'math', 'emoji', 'Arial',
    'Calibri', 'Cambria Math', 'Consolas', 'Segoe UI', 'Segoe UI Variable Display', 'Segoe UI Emoji', 'Times New Roman',
    'Microsoft YaHei', 'Yu Gothic', 'Malgun Gothic', 'Nirmala UI', 'No Such Font'];
  const TEXT = 'Hamburg 0123 fi Ж 漢字 한 ไทย नम 😀⚕️';
  const text = {}, sizes = {};
  for (const font of FONTS) {
    const css = `17.3px ${/[A-Z]/.test(font) ? `"${font}"` : font}`;
    text[font] = hash((paint) => { paint.font = css; paint.fillText(TEXT, 2, 30); });
    sizes[font] = () => {
      const [, paint] = surface(1, 1);
      paint.font = css;
      const size = paint.measureText(TEXT);
      return ['width', 'actualBoundingBoxLeft', 'actualBoundingBoxRight', 'actualBoundingBoxAscent',
        'actualBoundingBoxDescent', 'fontBoundingBoxAscent', 'fontBoundingBoxDescent', 'hangingBaseline',
        'ideographicBaseline'].map((name) => size[name]);
    };
  }
  const shapes = {
    arcs: hash((p) => {
      p.arc(40, 30, 25.3, 0, 5); p.stroke(); p.ellipse(120, 30, 40.7, 11, 1, 0, 6); p.fill('evenodd');
    }),
    gradient: hash((p) => {
      const fill = p.createConicGradient(0.7, 90, 30);
      ['red', 'oklch(0.7 0.2 140)', 'color(display-p3 0 0 1)'].forEach((c, i) => fill.addColorStop(i / 2, c));
      p.fillStyle = fill; p.fillRect(0, 0, 240, 60);
    }),
    shadow: hash((p) => { p.shadowBlur = 9; p.shadowColor = 'teal'; p.fillRect(60.5, 20.5, 90, 13); }),
    filter: hash((p) => {
      p.filter = 'blur(2px) hue-rotate(40deg)'; p.fillStyle = 'orange'; p.fillRect(60, 20, 90, 20);
    }),
    blending: hash((p) => ['multiply', 'luminosity', 'color-dodge'].forEach((mode, i) => {
      p.globalCompositeOperation = mode; p.fillStyle = `hsl(${i * 100} 70% 50% / 0.6)`;
      p.fillRect(i * 40, i * 9, 90, 40);
    })),
    outlined: hash((p) => { p.font = 'italic 700 33px Arial'; p.lineWidth = 1.7; p.strokeText('Outline', 9, 41); }),
  };
  const picture = (type) => async () => {
    const [canvas, paint] = surface(64, 64);
    paint.fillStyle = paint.createLinearGradient(0, 0, 64, 64);
    ['navy', 'gold'].forEach((color, i) => paint.fillStyle.addColorStop(i, color));
    paint.fillRect(0, 0, 64, 64); paint.fillStyle = 'red'; paint.fillText('Aa', 9, 30);
    const made = await canvas.convertToBlob({type, quality: 0.7});
    return `${made.type} ${made.size} ${await self.luzarixHex(new Uint8Array(await made.arrayBuffer()))}`;
  };
  const encoded = Object.fromEntries(['image/png', 'image/jpeg', 'image/webp', 'image/avif'].map(
    (type) => [type, picture(type)]));

  // The card computes these itself: a number per function and argument, in the shader's own precision.
  const FUNCTIONS = ['sin(x)', 'cos(x)', 'tan(x)', 'asin(fract(x))', 'atan(x, 0.7)', 'exp(x)', 'log(x + 1.1)',
    'pow(x + 1.1, 2.3)', 'sqrt(x)', 'inversesqrt(x + 0.1)', 'fract(x * 97.3)', 'mod(x, 0.37)', 'tanh(x)',
    'dFdx(x * x)'];
  const shader = (kind) => (body) => async () => {
    const gl = new OffscreenCanvas(64, 1).getContext('webgl2');
    gl.getExtension('EXT_color_buffer_float');
    const program = gl.createProgram();
    const whole = 'void main() { gl_Position = vec4(ivec2(gl_VertexID & 1, gl_VertexID >> 1) * 4 - 1, 0, 1); }';
    const each = `precision ${kind} float; out vec4 o; void main() { ${kind} float x = gl_FragCoord.x / 11.; ` +
      `o = vec4(${body}); }`;
    for (const [type, source] of [[gl.VERTEX_SHADER, whole], [gl.FRAGMENT_SHADER, each]]) {
      const part = gl.createShader(type);
      gl.shaderSource(part, `#version 300 es\n${source}`); gl.compileShader(part); gl.attachShader(program, part);
    }
    gl.linkProgram(program); gl.useProgram(program);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture()); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, 64, 1);
    gl.bindFramebuffer(gl.FRAMEBUFFER, gl.createFramebuffer());
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D,
      gl.getParameter(gl.TEXTURE_BINDING_2D), 0);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    const numbers = new Float32Array(256);
    gl.readPixels(0, 0, 64, 1, gl.RGBA, gl.FLOAT, numbers);
    return `${gl.getError()} ${await self.luzarixHex(new Uint8Array(numbers.buffer))}`;
  };
  const sound = (build) => async () => {
    const audio = new OfflineAudioContext(1, 22050, 44100);
    build(audio, audio.destination);
    const samples = (await audio.startRendering()).getChannelData(0);
    return self.luzarixHex(new Uint8Array(samples.buffer));
  };
  const tone = (audio, type) => { const o = new OscillatorNode(audio, {type, frequency: 987.6}); o.start(); return o; };
  const sounds = {
    triangle: sound((a, out) => tone(a, 'triangle').connect(out)),
    compressed: sound((a, out) => tone(a, 'sawtooth').connect(new DynamicsCompressorNode(a, {ratio: 12})).connect(out)),
    filtered: sound((a, out) => tone(a, 'square').connect(new BiquadFilterNode(a, {type: 'bandpass', Q: 7}))
      .connect(out)),
    shaped: sound((a, out) => tone(a, 'sine').connect(new WaveShaperNode(a, {curve: [-1, 0.3, 1], oversample: '4x'}))
      .connect(out)),
    placed: sound((a, out) => tone(a, 'sine').connect(new PannerNode(a, {panningModel: 'HRTF', positionX: 2}))
      .connect(out)),
  };
  const CODECS = ['avc1.42E01E', 'avc1.640028', 'hvc1.1.6.L93.B0', 'vp8', 'vp09.00.10.08', 'av01.0.04M.08'];
  const supports = (side, more) => Object.fromEntries(CODECS.flatMap((codec) => ['no-preference', 'prefer-hardware',
    'prefer-software'].map((way) => [`${codec} ${way}`, async () => (await side.isConfigSupported(
    {codec, hardwareAcceleration: way, ...more})).supported])));
  const offer = async () => {
    const call = new RTCPeerConnection();
    call.createDataChannel('a');
    ['audio', 'video'].forEach((kind) => call.addTransceiver(kind));
    const {sdp} = await call.createOffer();
    call.close();
    const drawn = /^(a=ice-ufrag:|a=ice-pwd:|a=fingerprint:sha-256 |o=- |a=msid:|a=ssrc:|a=ssrc-group:FID ).*$/gm;
    return sdp.replace(drawn, '$1').split('\n');
  };
  return {text: await all(text), sizes: await all(sizes), shapes: await all(shapes), encoded: await all(encoded),
    shader: await all(Object.fromEntries(['highp', 'mediump'].flatMap(
      (kind) => FUNCTIONS.map((body) => [`${kind} ${body}`, shader(kind)(body)])))),
    sounds: self.OfflineAudioContext ? await all(sounds) : null,
    encodes: await all(supports(VideoEncoder, {width: 1280, height: 720})),
    decodes: await all(supports(VideoDecoder, {})),
    offer: self.RTCPeerConnection ? await offer().catch(said) : null};
};
