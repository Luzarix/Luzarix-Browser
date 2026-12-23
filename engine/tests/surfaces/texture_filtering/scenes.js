// The scenes of `texture_filtering` (ADR 0012), for a window, a frame and a worker alike: a texture squeezed along one
// axis (the only pictures an anisotropic filter changes) read with every kind of sampler, pictures it must leave alone,
// and what a page can ask the context about it. Every picture is reported as the SHA-256 of its pixels.
"use strict";

const SIZE = 128;
const TEXTURE = 256;
const LEVELS = [2, 4, 8, 16];

const VERTEX = `attribute vec2 at; varying vec2 uv; uniform vec2 repeat;
void main() { uv = (at * 0.5 + 0.5) * repeat; gl_Position = vec4(at, 0.0, 1.0); }`;
const SAMPLE = `precision highp float; varying vec2 uv; uniform sampler2D image;
void main() { gl_FragColor = texture2D(image, uv); }`;
const COLOURS = `precision highp float; varying vec2 uv;
void main() { gl_FragColor = vec4(uv, 1.0 - uv.x * uv.y, 1.0); }`;

async function sha256(bytes) {
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
  return Array.from(digest, (b) => b.toString(16).padStart(2, "0")).join("");
}

function texels() {
  const data = new Uint8Array(TEXTURE * TEXTURE * 4);
  for (let i = 0; i < TEXTURE * TEXTURE; i++) {
    const x = i % TEXTURE, y = (i / TEXTURE) | 0;
    data.set([(x * 37 + y * 11) & 255, (x ^ y) & 255, (x * y) & 255, 255], i * 4);
  }
  return data;
}

function makeCanvas(width = SIZE, height = SIZE) {
  if (typeof document === "undefined") return new OffscreenCanvas(width, height);
  return Object.assign(document.createElement("canvas"), { width, height });
}

function program(gl, fragment) {
  const made = gl.createProgram();
  for (const [type, source] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, fragment]]) {
    const shader = gl.createShader(type);
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    gl.attachShader(made, shader);
  }
  gl.bindAttribLocation(made, 0, "at");
  gl.linkProgram(made);
  return made;
}

// `repeat`: how often the texture fits into the picture along each axis ([9, 0.5] squeezes it 18 times more in x).
function draw(gl, fragment, points, repeat) {
  const used = program(gl, fragment);
  gl.useProgram(used);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(points), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  gl.uniform2fv(gl.getUniformLocation(used, "repeat"), repeat);
  gl.clearColor(0, 0, 0, 1);
  gl.clear(gl.COLOR_BUFFER_BIT);
  gl.drawArrays(gl.TRIANGLES, 0, points.length / 2);
  const pixels = new Uint8Array(SIZE * SIZE * 4);
  gl.readPixels(0, 0, SIZE, SIZE, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
  return pixels;
}

const QUAD = [-1, -1, 3, -1, -1, 3];
const TRIANGLE = [-0.8, -0.7, 0.9, -0.5, 0.1, 0.85];
// More than 16 to 1, and between two mipmaps at every level: each level gives a picture of its own.
const SQUEEZED = [9, 0.5];

function textured(gl, min, mag, repeat, asked) {
  gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, TEXTURE, TEXTURE, 0, gl.RGBA, gl.UNSIGNED_BYTE, texels());
  gl.generateMipmap(gl.TEXTURE_2D);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, min);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, mag);
  const extension = gl.getExtension("EXT_texture_filter_anisotropic");
  if (asked > 1 && !extension) return null;
  if (asked > 1) gl.texParameterf(gl.TEXTURE_2D, extension.TEXTURE_MAX_ANISOTROPY_EXT, asked);
  return draw(gl, SAMPLE, QUAD, repeat);
}

// What the context says: nothing of it may tell the driver's setting.
function answers(gl) {
  const extension = gl.getExtension("EXT_texture_filter_anisotropic");
  gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
  const precision = gl.getShaderPrecisionFormat(gl.FRAGMENT_SHADER, gl.HIGH_FLOAT);
  const out = {
    attributes: gl.getContextAttributes(), extensions: gl.getSupportedExtensions(),
    samples: gl.getParameter(gl.SAMPLES), sample_buffers: gl.getParameter(gl.SAMPLE_BUFFERS),
    max_anisotropy: extension && gl.getParameter(extension.MAX_TEXTURE_MAX_ANISOTROPY_EXT),
    texture_anisotropy: extension && gl.getTexParameter(gl.TEXTURE_2D, extension.TEXTURE_MAX_ANISOTROPY_EXT),
    precision: [precision.rangeMin, precision.rangeMax, precision.precision],
  };
  if (gl.MAX_SAMPLES) {
    out.max_samples = gl.getParameter(gl.MAX_SAMPLES);
    out.format_samples = Array.from(gl.getInternalformatParameter(gl.RENDERBUFFER, gl.RGBA8, gl.SAMPLES));
  }
  return out;
}

function pixelsOf(canvas, flip) {
  const copy = makeCanvas();
  const context = copy.getContext("2d");
  context.drawImage(canvas, 0, 0);
  const image = context.getImageData(0, 0, SIZE, SIZE).data;
  if (!flip) return image;
  const rows = new Uint8Array(image.length);
  for (let y = 0; y < SIZE; y++) {
    rows.set(image.subarray(y * SIZE * 4, (y + 1) * SIZE * 4), (SIZE - 1 - y) * SIZE * 4);
  }
  return rows;
}

async function pngPixels(canvas, flip) {
  const blob = canvas.convertToBlob ? await canvas.convertToBlob()
                                    : await new Promise((done) => canvas.toBlob(done));
  return pixelsOf(await createImageBitmap(blob), flip);
}

async function webglReport(type) {
  const canvas = makeCanvas();
  const gl = canvas.getContext(type, { antialias: true, preserveDrawingBuffer: true, alpha: false });
  if (!gl) return null;
  const scenes = {
    single: [gl.LINEAR, gl.LINEAR, SQUEEZED], mipmapped: [gl.LINEAR_MIPMAP_LINEAR, gl.LINEAR, SQUEEZED],
    nearest: [gl.NEAREST, gl.NEAREST, SQUEEZED], nearest_mipmaps: [gl.NEAREST_MIPMAP_LINEAR, gl.NEAREST, SQUEEZED],
    linear_near_mipmap: [gl.LINEAR_MIPMAP_NEAREST, gl.LINEAR, SQUEEZED],
    exact: [gl.LINEAR, gl.LINEAR, [0.5, 0.5]], enlarged: [gl.LINEAR, gl.LINEAR, [0.2, 0.2]],
    smaller: [gl.LINEAR_MIPMAP_LINEAR, gl.LINEAR, [3, 3]],
    smaller_near_mipmap: [gl.LINEAR_MIPMAP_NEAREST, gl.LINEAR, [3, 3]],
  };
  const pictures = {}, asked = {};
  for (const [name, [min, mag, repeat]] of Object.entries(scenes)) {
    pictures[name] = await sha256(textured(gl, min, mag, repeat, 1));
  }
  for (const level of LEVELS) {
    const drawn = Object.entries(scenes).map(([name, scene]) => [name, textured(gl, ...scene, level)]);
    if (drawn[0][1]) {
      asked[level] = Object.fromEntries(await Promise.all(drawn.map(async ([name, p]) => [name, await sha256(p)])));
    }
  }
  pictures.triangle = await sha256(draw(gl, COLOURS, TRIANGLE, [1, 1]));
  const read = await sha256(textured(gl, ...scenes.single, 1));
  const reads = { read_pixels: read, draw_image: await sha256(pixelsOf(canvas, true)),
                  png: await sha256(await pngPixels(canvas, true)) };
  const renderer = gl.getExtension("WEBGL_debug_renderer_info");
  return { pictures, asked, reads, answers: answers(gl), error: gl.getError(),
           renderer: renderer && gl.getParameter(renderer.UNMASKED_RENDERER_WEBGL) };
}

// The same squeeze through canvas 2D: large enough for a canvas on the GPU.
async function canvasReport() {
  const source = makeCanvas(TEXTURE, TEXTURE);
  source.getContext("2d").putImageData(new ImageData(new Uint8ClampedArray(texels()), TEXTURE, TEXTURE), 0, 0);
  const bitmap = await createImageBitmap(source);
  const out = {};
  for (const [name, quality, width, height] of [["squeezed", "low", 15, 256], ["squeezed_mipmaps", "medium", 15, 256],
                                                ["exact", "low", 256, 256]]) {
    const canvas = makeCanvas(512, 512);
    const context = canvas.getContext("2d", { alpha: false });
    context.imageSmoothingQuality = quality;
    context.drawImage(bitmap, 0, 0, width, height);
    out[name] = await sha256(context.getImageData(0, 0, 256, 256).data);
  }
  return out;
}

const WGSL = `@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var kind: sampler;
struct Out { @builtin(position) at: vec4f, @location(0) uv: vec2f };
@vertex fn vertex(@builtin(vertex_index) i: u32) -> Out {
  let p = array(vec2f(-1, -1), vec2f(3, -1), vec2f(-1, 3))[i];
  return Out(vec4f(p, 0, 1), (p * 0.5 + 0.5) * vec2f(9, 0.5));
}
@fragment fn fragment(in: Out) -> @location(0) vec4f { return textureSample(image, kind, in.uv); }`;

async function webgpuPicture(device, descriptor) {
  const texture = device.createTexture({ size: [TEXTURE, TEXTURE], format: "rgba8unorm",
                                         usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST });
  device.queue.writeTexture({ texture }, texels(), { bytesPerRow: TEXTURE * 4 }, [TEXTURE, TEXTURE]);
  const target = device.createTexture({ size: [SIZE, SIZE], format: "rgba8unorm",
                                        usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC });
  const buffer = device.createBuffer({ size: SIZE * SIZE * 4, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ });
  const module = device.createShaderModule({ code: WGSL });
  const pipeline = device.createRenderPipeline({ layout: "auto", vertex: { module },
                                                 fragment: { module, targets: [{ format: "rgba8unorm" }] } });
  const group = device.createBindGroup({ layout: pipeline.getBindGroupLayout(0), entries: [
    { binding: 0, resource: texture.createView() }, { binding: 1, resource: device.createSampler(descriptor) }] });
  const encoder = device.createCommandEncoder();
  const pass = encoder.beginRenderPass({ colorAttachments: [{ view: target.createView(), loadOp: "clear",
                                                              storeOp: "store", clearValue: [0, 0, 0, 1] }] });
  pass.setPipeline(pipeline);
  pass.setBindGroup(0, group);
  pass.draw(3);
  pass.end();
  encoder.copyTextureToBuffer({ texture: target }, { buffer, bytesPerRow: SIZE * 4 }, [SIZE, SIZE]);
  device.queue.submit([encoder.finish()]);
  await buffer.mapAsync(GPUMapMode.READ);
  return sha256(buffer.getMappedRange().slice(0));
}

async function webgpuReport() {
  const adapter = navigator.gpu && await navigator.gpu.requestAdapter();
  if (!adapter) return null;
  const device = await adapter.requestDevice();
  const linear = { minFilter: "linear", magFilter: "linear", mipmapFilter: "linear", addressModeU: "repeat",
                   addressModeV: "repeat" };
  const pictures = { single: await webgpuPicture(device, linear),
                     nearest: await webgpuPicture(device, { addressModeU: "repeat", addressModeV: "repeat" }) };
  const asked = {};
  for (const level of LEVELS) asked[level] = await webgpuPicture(device, { ...linear, maxAnisotropy: level });
  return { pictures, asked };
}

async function contextReport() {
  const report = { webgl: await webglReport("webgl"), webgl2: await webglReport("webgl2") };
  report.canvas = await canvasReport();
  report.webgpu = await webgpuReport().catch((error) => ({ error: String(error) }));
  return report;
}
