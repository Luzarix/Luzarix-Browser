# 20-fingerprint/graphics

Graphics surfaces: WebGL (row 8), WebGPU (row 9) and the GPU behaviour that follows them (row 34). A limit is
lowered where Blink reads it from the GPU, so the value a page reads and the one validation enforces are the same
number, never above the real GPU's. See `../README.md` for the rules of the hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `webgl-renderer-strings.patch` | `WebGLRenderingContextBase::getParameter()`: `UNMASKED_VENDOR_WEBGL`, `UNMASKED_RENDERER_WEBGL` | `luzarix::fingerprint::WebGlUnmaskedVendor()`, `WebGlUnmaskedRenderer()` | 8 |
| `webgl-parameters.patch` (spec `specs/webgl_parameters.py`) | `WebGLRenderingContextBase`: the limits read at context creation (`MAX_VIEWPORT_DIMS`, texture, cube map, 3D, array layer and renderbuffer sizes, vertex attributes, texture units), `MaxDrawBuffers()` / `MaxColorAttachments()`, `GetIntParameter()` and the other `getParameter()` readers, `ExtensionSupportedAndAllowed()`, `getShaderPrecisionFormat()`; `WebGL2RenderingContextBase`: sampler units, transform feedback attributes, uniform buffer bindings, `RenderbufferStorageHelper()` (samples) | `luzarix::fingerprint::WebGlIntLimit()` and the other limit functions, `WebGlWithinLimit()`, `WebGlExtensionOn()`, `WebGlShaderPrecision()` (reading points of Fury 0031, BSD-3) | 8, 34 |
| `webgpu.patch` (spec `specs/webgpu.py`) | `GPUAdapter`: `MakeFeatureNameSet()` (features), the constructor (vendor, architecture, device, description); `GPUSupportedLimits`: the constructor (adapter and device limits) and `Populate()` (a required limit above the reported one is refused); `GPU::requestAdapter()` (no adapter in the set: null) | `luzarix::fingerprint::WebGpuFeatureOn()`, `WebGpuAdapterInfo()`, `WebGpuLimit()`, `WebGpuLimitRefusal()`, `WebGpuAdapterHidden()` (reading points of Fury 0032, BSD-3) | 9, 34 |
