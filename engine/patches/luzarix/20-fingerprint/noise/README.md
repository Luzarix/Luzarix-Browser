# 20-fingerprint/noise

Readback noise: canvas (row 10), WebGL readPixels (row 8), audio with its output values (row 11), client rects
(row 13, off by default, only in what the APIs return). See `../README.md` for the rules of the hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `canvas-readback.patch` | `HTMLCanvasElement::ToDataURLInternal()`, `toBlob()`, `OffscreenCanvas::convertToBlob()` (`CanvasAsyncBlobCreator::ApplyReadbackNoise()`), `BaseRenderingContext2D::getImageDataInternal()` | `luzarix::fingerprint::NoisedEncoderPixels()`, `NoiseImageData()` (edge noise ported from Fury 0030, BSD-3) | 10 |
| `webgl-readback.patch` (spec `specs/webgl_readback.py`) | `WebGLRenderingContextBase::ReadPixelsHelper()`: RGBA / UNSIGNED_BYTE into client memory with default row packing | `luzarix::fingerprint::NoiseWebGlPixels()` (the canvas edge noise without opaque blends, readback point of Fury 0031, BSD-3) | 8 |
| `audio.patch` (spec `specs/audio.py`) | `AudioContext::Create()` (sample rate when the page names none), the `AudioContext` constructor (`baseLatency` of the interactive hint), `RealtimeAudioDestinationHandler::MaxChannelCount()`, `OfflineAudioContext::OnChunkRendered()`, `AnalyserNode::getFloatFrequencyData()` / `getFloatTimeDomainData()` | `luzarix::fingerprint::AudioSampleRate()`, `AudioBaseLatency()`, `AudioMaxChannelCount()`, `NoiseRenderedChannel()`, `NoiseAnalyserFrequencies()`, `NoiseAnalyserSamples()` (sample noise and reading points of Fury 0040, BSD-3) | 11 |
| `client-rects.patch` (spec `specs/client_rects.py`) | `Element::getClientRects()`, `Element::GetBoundingClientRectForBinding()`, `Range::getClientRects()`, `Range::getBoundingClientRect()` (the binding paths; Blink's own callers keep exact rectangles) | `luzarix::fingerprint::NoiseClientRects()`, `NoisedClientRect()`, `NoiseClientQuads()` (reading points of fingerprint-chromium 014, edge noise of Fury 0033, BSD-3) | 13 |
