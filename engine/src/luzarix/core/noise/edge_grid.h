// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//
// The pixels of a canvas readback as the edge noise sees them: by canvas
// coordinates, with their four neighbours. Part of the port of Fury's canvas
// noise (see canvas_edge_noise.cc and NOTICE).

#ifndef LUZARIX_CORE_NOISE_EDGE_GRID_H_
#define LUZARIX_CORE_NOISE_EDGE_GRID_H_

#include <cstddef>
#include <cstdint>
#include <span>

#include "luzarix/core/noise/canvas_edge_noise.h"

namespace luzarix::core::edge {

// The original pixels addressed by canvas coordinates.
class Grid {
 public:
  Grid(std::span<const uint8_t> pixels, const EdgeNoiseLayout& layout)
      : pixels_(pixels), layout_(layout) {}

  // Inside the canvas and inside the buffers.
  bool Usable(int x, int y) const;
  size_t At(int x, int y) const;
  bool Holds(size_t p) const { return p + 3 < pixels_.size(); }
  bool Equal(size_t a, size_t b) const;
  uint8_t Channel(size_t p, size_t c) const { return pixels_[p + c]; }
  uint8_t Alpha(size_t p) const { return pixels_[p + 3]; }

 private:
  std::span<const uint8_t> pixels_;
  const EdgeNoiseLayout& layout_;
};

struct Neighbourhood {
  bool all_equal = true;
  bool none_equal = true;
  bool all_opaque = true;
};

// How the pixel at |p| (canvas |x|, |y|) compares with its neighbours.
Neighbourhood Classify(const Grid& grid, int x, int y, size_t p);

// Whether the opaque pixel |p| is a blend of two unlike neighbours: its colour
// lies on the segment between theirs, as where antialiased text or a blended
// shape meets a fill. Rasterisers differ there. An opaque colour unrelated to
// its neighbours (pixels painted one by one) is exact in every rasteriser, so
// it never moves.
bool BlendOfNeighbours(const Grid& grid, int x, int y, size_t p);

// Whether the half-covered pixel |p| is the edge of a shape: a neighbour of
// higher coverage has its colour, unpremultiplied and within the rounding of
// the lower coverage. A half-transparent colour painted on its own is exact in
// every rasteriser.
bool EdgeOfShape(const Grid& grid, int x, int y, size_t p);

}  // namespace luzarix::core::edge

#endif  // LUZARIX_CORE_NOISE_EDGE_GRID_H_
