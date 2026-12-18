// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_NOISE_WEBGL_READBACK_H_
#define LUZARIX_RENDERER_FINGERPRINT_NOISE_WEBGL_READBACK_H_

#include <cstddef>
#include <cstdint>

// The profile's WebGL noise on readPixels() (row 8): the canvas edge noise
// (core/noise/canvas_edge_noise.h) without the opaque blends — a shaded
// interior is a smooth ramp a page can check — so only coverage at
// antialiased edges moves, decided at absolute framebuffer coordinates: two
// reads of the same pixels agree.
namespace luzarix::fingerprint {

// |data| (|size| bytes) holds the |width| x |height| RGBA / UNSIGNED_BYTE
// pixels readPixels() just read at (|x|, |y|), each row padded to
// |alignment| (PACK_ALIGNMENT). Noised in place; nothing happens without a
// model, with the WebGL noise off, or when the sizes do not fit.
void NoiseWebGlPixels(int x,
                      int y,
                      int width,
                      int height,
                      int alignment,
                      uint8_t* data,
                      size_t size);

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_NOISE_WEBGL_READBACK_H_
