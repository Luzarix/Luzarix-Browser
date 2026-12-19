// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//
// Grid and Classify are ported from Fury's fury_flat.h (core/patches/
// 0030-canvas-noise.patch, commit 53f7807), Copyright 2026 The Fury Authors,
// BSD-3-Clause; see NOTICE. BlendOfNeighbours and EdgeOfShape are ours: Fury
// moved every pixel unlike its neighbours, which a page painting random
// pixels one by one reads back changed (CreepJS's "rgba noise").

#include "luzarix/core/noise/edge_grid.h"

#include <array>
#include <cstdlib>
#include <utility>

namespace luzarix::core::edge {

namespace {

constexpr std::array<std::pair<int, int>, 4> kNeighbours = {
    {{-1, 0}, {1, 0}, {0, -1}, {0, 1}}};

// The smallest difference of two colours worth calling a blend between them.
constexpr int kMinBlendSpan = 24;
// The least coverage an edge pixel moves at: below it the unpremultiplied
// colour is too coarse to tell a shape's edge from any other colour.
constexpr int kMinEdgeAlpha = 32;

// The usable neighbours of (x, y); returns how many.
int Around(const Grid& grid, int x, int y, std::array<size_t, 4>& out) {
  int count = 0;
  for (const auto& [dx, dy] : kNeighbours) {
    if (grid.Usable(x + dx, y + dy)) {
      const size_t q = grid.At(x + dx, y + dy);
      if (grid.Holds(q)) {
        out[count++] = q;
      }
    }
  }
  return count;
}

// Whether |p| lies on the segment from |a| to |b|, every channel within one
// level of the same mix (the rounding of a blend and of its neighbours).
bool OnSegment(const Grid& grid, size_t p, size_t a, size_t b) {
  int span = 0;
  size_t widest = 0;
  for (size_t c = 0; c < 3; ++c) {
    const int d = std::abs(grid.Channel(b, c) - grid.Channel(a, c));
    if (d > span) {
      span = d;
      widest = c;
    }
  }
  if (span < kMinBlendSpan) {
    return false;
  }
  const double t =
      static_cast<double>(grid.Channel(p, widest) - grid.Channel(a, widest)) /
      (grid.Channel(b, widest) - grid.Channel(a, widest));
  if (t <= 0.0 || t >= 1.0) {
    return false;
  }
  for (size_t c = 0; c < 3; ++c) {
    const double expected =
        grid.Channel(a, c) + t * (grid.Channel(b, c) - grid.Channel(a, c));
    const double off = expected - grid.Channel(p, c);
    if (off > 1.0 || off < -1.0) {
      return false;
    }
  }
  return true;
}

}  // namespace

bool Grid::Usable(int x, int y) const {
  const PixelRect& c = layout_.covered;
  return x >= 0 && y >= 0 && x < layout_.canvas_width &&
         y < layout_.canvas_height && x >= c.x && y >= c.y &&
         x < c.x + c.width && y < c.y + c.height;
}

size_t Grid::At(int x, int y) const {
  return static_cast<size_t>(y - layout_.covered.y) * layout_.row_bytes +
         static_cast<size_t>(x - layout_.covered.x) * 4;
}

bool Grid::Equal(size_t a, size_t b) const {
  return pixels_[a] == pixels_[b] && pixels_[a + 1] == pixels_[b + 1] &&
         pixels_[a + 2] == pixels_[b + 2] && pixels_[a + 3] == pixels_[b + 3];
}

Neighbourhood Classify(const Grid& grid, int x, int y, size_t p) {
  Neighbourhood result;
  std::array<size_t, 4> around{};
  const int count = Around(grid, x, y, around);
  for (int i = 0; i < count; ++i) {
    const bool same = grid.Equal(p, around[i]);
    result.all_equal = result.all_equal && same;
    result.none_equal = result.none_equal && !same;
    result.all_opaque = result.all_opaque && grid.Alpha(around[i]) == 255;
  }
  return result;
}

bool BlendOfNeighbours(const Grid& grid, int x, int y, size_t p) {
  std::array<size_t, 4> around{};
  const int count = Around(grid, x, y, around);
  for (int i = 0; i < count; ++i) {
    for (int j = i + 1; j < count; ++j) {
      if (OnSegment(grid, p, around[i], around[j])) {
        return true;
      }
    }
  }
  return false;
}

bool EdgeOfShape(const Grid& grid, int x, int y, size_t p) {
  const int alpha = grid.Alpha(p);
  if (alpha < kMinEdgeAlpha) {
    return false;
  }
  const int tolerance = 255 / (2 * alpha) + 1;
  std::array<size_t, 4> around{};
  const int count = Around(grid, x, y, around);
  for (int i = 0; i < count; ++i) {
    const size_t q = around[i];
    const int other = grid.Alpha(q);
    if (other <= alpha) {
      continue;
    }
    bool same = true;
    for (size_t c = 0; c < 3 && same; ++c) {
      const int mine = UnpremultiplyChannel(grid.Channel(p, c), alpha);
      const int theirs = UnpremultiplyChannel(grid.Channel(q, c), other);
      same = std::abs(mine - theirs) <= tolerance;
    }
    if (same) {
      return true;
    }
  }
  return false;
}

}  // namespace luzarix::core::edge
