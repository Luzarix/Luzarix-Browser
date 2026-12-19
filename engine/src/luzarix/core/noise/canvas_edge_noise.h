// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//
// The edge noise is ported from Fury's canvas noise (core/patches/
// 0030-canvas-noise.patch, fury_flat.h, commit 53f7807), Copyright 2026 The
// Fury Authors, BSD-3-Clause; see NOTICE.

#ifndef LUZARIX_CORE_NOISE_CANVAS_EDGE_NOISE_H_
#define LUZARIX_CORE_NOISE_CANVAS_EDGE_NOISE_H_

#include <cstddef>
#include <cstdint>
#include <span>

#include "luzarix/core/noise/seed.h"

namespace luzarix::core {

// Canvas noise that looks like another rasteriser, not like noise. What
// differs between machines is coverage at edges and the arithmetic of blends,
// so only those pixels move:
//  - transparent pixels and flat areas (every neighbour equal) never move;
//  - a partly covered pixel unlike every neighbour, at the edge of a shape (a
//    more covered neighbour has its colour), gets its coverage moved by one
//    step with the same colour (premultiplied channels scale with alpha), and
//    only when the result survives unpremultiplying and premultiplying again
//    unchanged;
//  - an opaque pixel unlike all four opaque neighbours whose colour is a mix
//    of two of them (antialiased text over a fill, blended shapes) moves one
//    level in one channel.
// Colours painted pixel by pixel are exact in every rasteriser and never move
// (CreepJS reads back a grid of random pixels: edge::BlendOfNeighbours).
// Pixels are premultiplied 8-bit RGBA or BGRA. Coordinates are absolute
// canvas coordinates and a neighbour outside the canvas is not considered, so
// a partial read decides every pixel exactly as a whole-canvas read does.

// The key of a profile's canvas noise: the same on every computer.
uint64_t CanvasNoiseKey(const Seed& seed);

// The key of a profile's WebGL readPixels() noise (the same rules, a key of
// its own, so the switches stay apart).
uint64_t WebGlNoiseKey(const Seed& seed);

struct PixelRect {
  int x = 0;
  int y = 0;
  int width = 0;
  int height = 0;
};

struct EdgeNoiseLayout {
  // Bytes between rows of the buffers.
  size_t row_bytes = 0;
  // The canvas rectangle the buffers hold.
  PixelRect covered;
  // The part of |covered| that is noised; the rest is the margin a partial
  // read supplies for its neighbours.
  PixelRect noised;
  int canvas_width = 0;
  int canvas_height = 0;
  // Red and blue swapped (BGRA).
  bool bgra = false;
  // Opaque pixels between unlike opaque neighbours move too. WebGL leaves
  // them: a smooth-shaded triangle differs from all neighbours everywhere.
  bool opaque_blends = true;
};

// Noises |noised|, a copy of |original|, laid out as |layout| says.
void ApplyEdgeNoise(uint64_t key,
                    std::span<const uint8_t> original,
                    std::span<uint8_t> noised,
                    const EdgeNoiseLayout& layout);

// Writes into |dst| the pixels the noise moved, and nothing else: |dst|
// already holds what the browser read, and every pixel the noise left alone
// stays exactly that. |source| is the part of |original| / |noised| (both
// premultiplied, |src_row_bytes| apart) that |dst| holds, starting at its
// first pixel; |dst| rows are |dst_row_bytes| apart, unpremultiplied when
// |dst_unpremul|.
void WriteNoised(std::span<const uint8_t> original,
                 std::span<const uint8_t> noised,
                 size_t src_row_bytes,
                 PixelRect source,
                 std::span<uint8_t> dst,
                 size_t dst_row_bytes,
                 bool dst_unpremul);

// One premultiplied channel |c| at alpha |a| unpremultiplied, rounding half
// up.
int UnpremultiplyChannel(int c, int a);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_NOISE_CANVAS_EDGE_NOISE_H_
