// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_NOISE_CANVAS_READBACK_H_
#define LUZARIX_RENDERER_FINGERPRINT_NOISE_CANVAS_READBACK_H_

#include <cstddef>
#include <cstdint>
#include <optional>
#include <vector>

#include "base/functional/function_ref.h"
#include "third_party/skia/include/core/SkPixmap.h"
#include "third_party/skia/include/core/SkPoint.h"
#include "third_party/skia/include/core/SkSize.h"

// The profile's canvas noise on every readback path (row 10): the encoder
// paths and getImageData move the same pixels the same way (the edge noise of
// core/noise/canvas_edge_noise.h, decided on premultiplied pixels at absolute
// canvas coordinates), so a decoded PNG and getImageData of the same canvas
// agree byte for byte, in windows and in workers.
namespace luzarix::fingerprint {

// toDataURL, toBlob and convertToBlob: |src| (the pixels an encoder is about
// to read) with the noise, in |src|'s own layout and alpha type and
// rowBytes() apart, for the encoder to read instead. Only moved pixels
// differ from |src|. nullopt when nothing applies: no model, noise off, not
// 8-bit RGBA or BGRA, nothing moved.
std::optional<std::vector<uint8_t>> NoisedEncoderPixels(const SkPixmap& src);

// Reads premultiplied pixels of the canvas at (x, y) into |pixels| laid out
// as |info| says (SkImage::readPixels).
using CanvasReader = base::FunctionRef<
    bool(const SkImageInfo& info, void* pixels, size_t row_bytes, int x, int y)>;

// getImageData: |out| holds the region at |origin| of a canvas of |canvas|
// size as Chrome read it; the pixels the noise moves are written over it.
void NoiseImageData(CanvasReader read,
                    SkISize canvas,
                    SkIPoint origin,
                    const SkPixmap& out);

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_NOISE_CANVAS_READBACK_H_
