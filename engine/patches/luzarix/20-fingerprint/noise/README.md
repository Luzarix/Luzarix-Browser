# 20-fingerprint/noise

Readback noise: canvas (row 10), WebGL readPixels (row 8); audio, client rects later (WU-B2-11). See `../README.md` for the rules of the hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `canvas-readback.patch` | `HTMLCanvasElement::ToDataURLInternal()`, `toBlob()`, `OffscreenCanvas::convertToBlob()` (`CanvasAsyncBlobCreator::ApplyReadbackNoise()`), `BaseRenderingContext2D::getImageDataInternal()` | `luzarix::fingerprint::NoisedEncoderPixels()`, `NoiseImageData()` (edge noise ported from Fury 0030, BSD-3) | 10 |
| `webgl-readback.patch` (spec `specs/webgl_readback.py`) | `WebGLRenderingContextBase::ReadPixelsHelper()`: RGBA / UNSIGNED_BYTE into client memory with default row packing | `luzarix::fingerprint::NoiseWebGlPixels()` (the canvas edge noise without opaque blends, readback point of Fury 0031, BSD-3) | 8 |
