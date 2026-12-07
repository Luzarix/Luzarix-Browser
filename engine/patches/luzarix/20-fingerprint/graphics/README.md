# 20-fingerprint/graphics

Graphics surfaces: WebGL (row 8); WebGPU and GPU behaviour later (WU-B2-10). See `../README.md` for the rules of the hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `webgl-renderer-strings.patch` | `WebGLRenderingContextBase::getParameter()`: `UNMASKED_VENDOR_WEBGL`, `UNMASKED_RENDERER_WEBGL` | `luzarix::fingerprint::WebGlUnmaskedVendor()`, `WebGlUnmaskedRenderer()` | 8 |
