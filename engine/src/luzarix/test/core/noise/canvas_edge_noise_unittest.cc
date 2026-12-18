// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/noise/canvas_edge_noise.h"

#include <array>
#include <cstdint>
#include <vector>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

constexpr int kSize = 24;
constexpr size_t kRowBytes = kSize * 4;

// A premultiplied RGBA canvas: a transparent border, an opaque grey fill on
// the left, a band of half-covered pixels (an antialiased edge) and a
// checkerboard of two opaque colours on the right (a blend).
std::vector<uint8_t> Scene() {
  std::vector<uint8_t> pixels(kRowBytes * kSize, 0);
  for (int y = 2; y < kSize - 2; ++y) {
    for (int x = 2; x < kSize - 2; ++x) {
      const size_t p = static_cast<size_t>(y) * kRowBytes + x * 4;
      if (x < 8) {
        pixels[p] = pixels[p + 1] = pixels[p + 2] = 120;
        pixels[p + 3] = 255;
      } else if (x < 12) {
        const int a = 30 + 17 * ((x + 3 * y) % 11);
        pixels[p] = static_cast<uint8_t>(a * 200 / 255);
        pixels[p + 1] = static_cast<uint8_t>(a * 40 / 255);
        pixels[p + 2] = static_cast<uint8_t>(a * 90 / 255);
        pixels[p + 3] = static_cast<uint8_t>(a);
      } else {
        const bool odd = (x + y) % 2 == 1;
        pixels[p] = odd ? 10 : 200;
        pixels[p + 1] = odd ? 220 : 30;
        pixels[p + 2] = static_cast<uint8_t>(x * 7);
        pixels[p + 3] = 255;
      }
    }
  }
  return pixels;
}

EdgeNoiseLayout WholeCanvas() {
  EdgeNoiseLayout layout;
  layout.row_bytes = kRowBytes;
  layout.covered = {0, 0, kSize, kSize};
  layout.noised = layout.covered;
  layout.canvas_width = kSize;
  layout.canvas_height = kSize;
  return layout;
}

std::vector<uint8_t> Noised(uint64_t key, const std::vector<uint8_t>& scene) {
  std::vector<uint8_t> noised = scene;
  ApplyEdgeNoise(key, scene, noised, WholeCanvas());
  return noised;
}

int MovedPixels(const std::vector<uint8_t>& a, const std::vector<uint8_t>& b) {
  int moved = 0;
  for (size_t p = 0; p + 3 < a.size(); p += 4) {
    if (a[p] != b[p] || a[p + 1] != b[p + 1] || a[p + 2] != b[p + 2] ||
        a[p + 3] != b[p + 3]) {
      ++moved;
    }
  }
  return moved;
}

TEST(CanvasEdgeNoiseTest, SameKeySameNoiseOtherKeyOtherNoise) {
  const std::vector<uint8_t> scene = Scene();
  const std::vector<uint8_t> first = Noised(41, scene);
  EXPECT_EQ(first, Noised(41, scene));
  EXPECT_NE(first, Noised(42, scene));
  EXPECT_GT(MovedPixels(scene, first), 10);
}

TEST(CanvasEdgeNoiseTest, TransparentAndFlatPixelsNeverMove) {
  const std::vector<uint8_t> scene = Scene();
  const std::vector<uint8_t> noised = Noised(7, scene);
  for (int y = 0; y < kSize; ++y) {
    for (int x = 0; x < 8; ++x) {
      const size_t p = static_cast<size_t>(y) * kRowBytes + x * 4;
      for (size_t c = 0; c < 4; ++c) {
        EXPECT_EQ(scene[p + c], noised[p + c]) << x << "," << y;
      }
    }
  }
}

TEST(CanvasEdgeNoiseTest, PartialReadDecidesLikeAWholeRead) {
  const std::vector<uint8_t> scene = Scene();
  const std::vector<uint8_t> whole = Noised(99, scene);
  // The region (9, 5) 10x7 with a one-pixel margin, in its own buffer.
  const PixelRect region = {9, 5, 10, 7};
  const PixelRect margin = {8, 4, 12, 9};
  const size_t row_bytes = static_cast<size_t>(margin.width) * 4;
  std::vector<uint8_t> part(row_bytes * margin.height);
  for (int y = 0; y < margin.height; ++y) {
    for (int x = 0; x < margin.width * 4; ++x) {
      part[y * row_bytes + x] =
          scene[(margin.y + y) * kRowBytes + margin.x * 4 + x];
    }
  }
  std::vector<uint8_t> noised = part;
  EdgeNoiseLayout layout = WholeCanvas();
  layout.row_bytes = row_bytes;
  layout.covered = margin;
  layout.noised = region;
  ApplyEdgeNoise(99, part, noised, layout);
  for (int y = 0; y < region.height; ++y) {
    for (int x = 0; x < region.width * 4; ++x) {
      EXPECT_EQ(noised[(y + 1) * row_bytes + 4 + x],
                whole[(region.y + y) * kRowBytes + region.x * 4 + x]);
    }
  }
}

TEST(CanvasEdgeNoiseTest, MovedCoverageKeepsTheColourAndRoundTrips) {
  const std::vector<uint8_t> scene = Scene();
  const std::vector<uint8_t> noised = Noised(5, scene);
  for (size_t p = 0; p + 3 < scene.size(); p += 4) {
    const int a = noised[p + 3];
    if (a == scene[p + 3] || a == 255) {
      continue;
    }
    EXPECT_LE(a - scene[p + 3], 1);
    EXPECT_GE(a - scene[p + 3], -1);
    for (size_t c = 0; c < 3; ++c) {
      const int u = UnpremultiplyChannel(noised[p + c], a);
      EXPECT_EQ((u * a + 127) / 255, noised[p + c]);
    }
  }
}

TEST(CanvasEdgeNoiseTest, OpaqueBlendsStayWhenSwitchedOff) {
  const std::vector<uint8_t> scene = Scene();
  std::vector<uint8_t> noised = scene;
  EdgeNoiseLayout layout = WholeCanvas();
  layout.opaque_blends = false;
  ApplyEdgeNoise(5, scene, noised, layout);
  for (size_t p = 0; p + 3 < scene.size(); p += 4) {
    if (scene[p + 3] == 255) {
      EXPECT_EQ(scene[p], noised[p]);
      EXPECT_EQ(scene[p + 1], noised[p + 1]);
      EXPECT_EQ(scene[p + 2], noised[p + 2]);
    }
  }
}

TEST(CanvasEdgeNoiseTest, WriteNoisedWritesOnlyMovedPixels) {
  const std::vector<uint8_t> scene = Scene();
  const std::vector<uint8_t> noised = Noised(3, scene);
  std::vector<uint8_t> dst(scene.size(), 0xAB);
  WriteNoised(scene, noised, kRowBytes, {0, 0, kSize, kSize}, dst, kRowBytes,
              /*dst_unpremul=*/true);
  int written = 0;
  for (size_t p = 0; p + 3 < scene.size(); p += 4) {
    const bool moved = scene[p] != noised[p] || scene[p + 1] != noised[p + 1] ||
                       scene[p + 2] != noised[p + 2] ||
                       scene[p + 3] != noised[p + 3];
    if (!moved) {
      EXPECT_EQ(dst[p], 0xAB);
      continue;
    }
    ++written;
    const int a = noised[p + 3];
    EXPECT_EQ(dst[p + 3], a);
    EXPECT_EQ(dst[p], a < 255 ? UnpremultiplyChannel(noised[p], a) : noised[p]);
  }
  EXPECT_GT(written, 0);
}

TEST(CanvasEdgeNoiseTest, KeyComesFromTheSeed) {
  std::array<uint8_t, Seed::kSize> bytes = {};
  bytes[0] = 1;
  const uint64_t first = CanvasNoiseKey(Seed(bytes));
  EXPECT_EQ(first, CanvasNoiseKey(Seed(bytes)));
  bytes[0] = 2;
  EXPECT_NE(first, CanvasNoiseKey(Seed(bytes)));
  EXPECT_NE(WebGlNoiseKey(Seed(bytes)), CanvasNoiseKey(Seed(bytes)));
  EXPECT_EQ(WebGlNoiseKey(Seed(bytes)), WebGlNoiseKey(Seed(bytes)));
}

}  // namespace
}  // namespace luzarix::core
