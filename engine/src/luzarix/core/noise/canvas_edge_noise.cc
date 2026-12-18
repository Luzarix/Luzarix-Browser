// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//
// Ported from Fury's fury_flat.h (core/patches/0030-canvas-noise.patch,
// commit 53f7807), Copyright 2026 The Fury Authors, BSD-3-Clause; see NOTICE.
// The measurements behind each rule are Fury's (pixelscan, BrowserScan,
// fv.pro checks of 2026-09 to 2026-11).

#include "luzarix/core/noise/canvas_edge_noise.h"

#include <array>
#include <utility>

namespace luzarix::core {

namespace {

constexpr std::array<std::pair<int, int>, 4> kNeighbours = {
    {{-1, 0}, {1, 0}, {0, -1}, {0, 1}}};

uint64_t Mix(uint64_t z) {
  z += 0x9e3779b97f4a7c15ULL;
  z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL;
  z = (z ^ (z >> 27)) * 0x94d049bb133111ebULL;
  return z ^ (z >> 31);
}

int Premultiply(int u, int a) {
  return (u * a + 127) / 255;
}

// Whether a moved half-transparent channel survives what a page does with
// it: unpremultiplied (getImageData, PNG), premultiplied again (drawn onto
// another canvas), read back. A value exactly between two unpremultiplied
// values is refused too: GPU and CPU readbacks round it differently.
bool RoundTrips(int c, int a) {
  return (c * 255 % a) * 2 != a &&
         Premultiply(UnpremultiplyChannel(c, a), a) == c;
}

// The original pixels addressed by canvas coordinates.
class Grid {
 public:
  Grid(std::span<const uint8_t> pixels, const EdgeNoiseLayout& layout)
      : pixels_(pixels), layout_(layout) {}

  bool Usable(int x, int y) const {
    const PixelRect& c = layout_.covered;
    return x >= 0 && y >= 0 && x < layout_.canvas_width &&
           y < layout_.canvas_height && x >= c.x && y >= c.y &&
           x < c.x + c.width && y < c.y + c.height;
  }
  size_t At(int x, int y) const {
    return static_cast<size_t>(y - layout_.covered.y) * layout_.row_bytes +
           static_cast<size_t>(x - layout_.covered.x) * 4;
  }
  bool Holds(size_t p) const { return p + 3 < pixels_.size(); }
  bool Equal(size_t a, size_t b) const {
    return pixels_[a] == pixels_[b] && pixels_[a + 1] == pixels_[b + 1] &&
           pixels_[a + 2] == pixels_[b + 2] && pixels_[a + 3] == pixels_[b + 3];
  }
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

Neighbourhood Classify(const Grid& grid, int x, int y, size_t p) {
  Neighbourhood result;
  for (const auto& [dx, dy] : kNeighbours) {
    if (!grid.Usable(x + dx, y + dy)) {
      continue;
    }
    const size_t q = grid.At(x + dx, y + dy);
    if (!grid.Holds(q)) {
      continue;
    }
    const bool same = grid.Equal(p, q);
    result.all_equal = result.all_equal && same;
    result.none_equal = result.none_equal && !same;
    result.all_opaque = result.all_opaque && grid.Alpha(q) == 255;
  }
  return result;
}

// Coverage one step up or down, the same colour at the new coverage.
void MoveCoverage(std::span<const uint8_t> original,
                  std::span<uint8_t> noised,
                  size_t p,
                  uint64_t h) {
  const int alpha = original[p + 3];
  const int next = (h & 2) ? alpha + 1 : alpha - 1;
  const int a2 = next < 1 ? 1 : (next > 254 ? 254 : next);
  noised[p + 3] = static_cast<uint8_t>(a2);
  for (size_t c = 0; c < 3; ++c) {
    const int scaled = (original[p + c] * a2 + alpha / 2) / alpha;
    noised[p + c] = static_cast<uint8_t>(scaled > a2 ? a2 : scaled);
  }
  if (!RoundTrips(noised[p], a2) || !RoundTrips(noised[p + 1], a2) ||
      !RoundTrips(noised[p + 2], a2)) {
    for (size_t c = 0; c < 4; ++c) {
      noised[p + c] = original[p + c];
    }
  }
}

// One level of one colour channel.
void MoveChannel(std::span<uint8_t> noised, size_t p, uint64_t h, bool bgra) {
  const size_t colour = (h >> 3) % 3;
  const size_t channel = (bgra && colour != 1) ? 2 - colour : colour;
  const int v = noised[p + channel];
  const int up = v < 255 ? v + 1 : v - 1;
  const int down = v > 0 ? v - 1 : v + 1;
  noised[p + channel] = static_cast<uint8_t>(((h >> 5) & 1) ? up : down);
}

}  // namespace

uint64_t CanvasNoiseKey(const Seed& seed) {
  NoiseStream stream(seed, "canvas", "edge");
  return stream.Next();
}

uint64_t WebGlNoiseKey(const Seed& seed) {
  NoiseStream stream(seed, "webgl", "edge");
  return stream.Next();
}

int UnpremultiplyChannel(int c, int a) {
  if (a <= 0) {
    return 0;
  }
  const int u = (c * 255 + a / 2) / a;
  return u > 255 ? 255 : u;
}

void ApplyEdgeNoise(uint64_t key,
                    std::span<const uint8_t> original,
                    std::span<uint8_t> noised,
                    const EdgeNoiseLayout& layout) {
  const Grid grid(original, layout);
  const PixelRect& area = layout.noised;
  for (int y = area.y; y < area.y + area.height; ++y) {
    for (int x = area.x; x < area.x + area.width; ++x) {
      if (!grid.Usable(x, y)) {
        continue;
      }
      const size_t p = grid.At(x, y);
      if (!grid.Holds(p) || p + 3 >= noised.size() || grid.Alpha(p) == 0) {
        continue;
      }
      const Neighbourhood around = Classify(grid, x, y, p);
      if (around.all_equal) {
        continue;
      }
      const uint64_t h = Mix(key ^ (static_cast<uint64_t>(x) * 0x100000001b3ULL) ^
                             (static_cast<uint64_t>(y) << 32));
      if (h & 1) {
        continue;
      }
      if (grid.Alpha(p) < 255) {
        if (around.none_equal) {
          MoveCoverage(original, noised, p, h);
        }
      } else if (layout.opaque_blends && around.none_equal &&
                 around.all_opaque) {
        MoveChannel(noised, p, h, layout.bgra);
      }
    }
  }
}

void WriteNoised(std::span<const uint8_t> original,
                 std::span<const uint8_t> noised,
                 size_t src_row_bytes,
                 PixelRect source,
                 std::span<uint8_t> dst,
                 size_t dst_row_bytes,
                 bool dst_unpremul) {
  for (int y = 0; y < source.height; ++y) {
    for (int x = 0; x < source.width; ++x) {
      const size_t s = static_cast<size_t>(source.y + y) * src_row_bytes +
                       static_cast<size_t>(source.x + x) * 4;
      const size_t d = static_cast<size_t>(y) * dst_row_bytes +
                       static_cast<size_t>(x) * 4;
      if (s + 3 >= original.size() || s + 3 >= noised.size() ||
          d + 3 >= dst.size()) {
        continue;
      }
      if (original[s] == noised[s] && original[s + 1] == noised[s + 1] &&
          original[s + 2] == noised[s + 2] &&
          original[s + 3] == noised[s + 3]) {
        continue;
      }
      const int a = noised[s + 3];
      for (size_t c = 0; c < 3; ++c) {
        dst[d + c] = static_cast<uint8_t>(
            dst_unpremul && a < 255 ? UnpremultiplyChannel(noised[s + c], a)
                                    : noised[s + c]);
      }
      dst[d + 3] = static_cast<uint8_t>(a);
    }
  }
}

}  // namespace luzarix::core
