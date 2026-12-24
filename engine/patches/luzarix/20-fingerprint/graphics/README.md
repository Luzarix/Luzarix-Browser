# 20-fingerprint/graphics

Graphics surfaces: WebGL (row 8), WebGPU (row 9), the GPU behaviour that follows them (row 34) and the driver's
filtering behind their pictures (ADR 0012). A limit is lowered where Blink reads it from the GPU, so the value a page
reads and the one validation enforces are the same number, never above the real GPU's. See `../README.md` for the
rules of the hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `webgl-renderer-strings.patch` (spec `specs/webgl_strings.py`) | `WebGLRenderingContextBase::getParameter()`: `UNMASKED_VENDOR_WEBGL`, `UNMASKED_RENDERER_WEBGL`; the driver is asked first, so the answer takes as long as Chrome's (sites time it) | `luzarix::fingerprint::WebGlUnmaskedVendor()`, `WebGlUnmaskedRenderer()` | 8 |
| `webgl-parameters.patch` (spec `specs/webgl_parameters.py`) | `WebGLRenderingContextBase`: the limits read at context creation (`MAX_VIEWPORT_DIMS`, texture, cube map, 3D, array layer and renderbuffer sizes, vertex attributes, texture units), `MaxDrawBuffers()` / `MaxColorAttachments()`, `GetIntParameter()` and the other `getParameter()` readers, `ExtensionSupportedAndAllowed()`, `getShaderPrecisionFormat()`; `WebGL2RenderingContextBase`: sampler units, transform feedback attributes, uniform buffer bindings, `RenderbufferStorageHelper()` (samples) | `luzarix::fingerprint::WebGlIntLimit()` and the other limit functions, `WebGlWithinLimit()`, `WebGlExtensionOn()`, `WebGlShaderPrecision()` (reading points of Fury 0031, BSD-3) | 8, 34 |
| `webgpu.patch` (spec `specs/webgpu.py`) | `GPUAdapter`: `MakeFeatureNameSet()` (features), the constructor (vendor, architecture, device, description); `GPUSupportedLimits`: the constructor (adapter and device limits) and `Populate()` (a required limit above the reported one is refused); `GPU::requestAdapter()` (no adapter in the set: null) | `luzarix::fingerprint::WebGpuFeatureOn()`, `WebGpuAdapterInfo()`, `WebGpuLimit()`, `WebGpuLimitRefusal()`, `WebGpuAdapterHidden()` (reading points of Fury 0032, BSD-3) | 9, 34 |
| `driver-filtering.patch` (spec `specs/driver_filtering.py`) | ANGLE: the creation of every Direct3D 11 sampler (`ResourceManager11.cpp`, all of WebGL); Dawn: `d3d11/SamplerD3D11.cpp` (Skia Graphite: canvas 2D and the page), `d3d12/SamplerD3D12.cpp` (WebGPU) | `luzarix::graphics::DriverSampler()`: the anisotropic filtering the graphics driver of the host's profile forces (ADR 0012), read once from the environment of the GPU process | 8, 9, 10 |
