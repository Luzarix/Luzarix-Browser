// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/frames/overlay.h"

#include <cstdint>
#include <vector>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core::frames {
namespace {

constexpr uint32_t kWidth = 4;
constexpr uint32_t kHeight = 3;

std::vector<uint8_t> Filled(size_t pixels, std::vector<uint8_t> pixel) {
  std::vector<uint8_t> out;
  for (size_t at = 0; at < pixels; ++at) {
    out.insert(out.end(), pixel.begin(), pixel.end());
  }
  return out;
}

std::vector<uint8_t> PixelAt(const std::vector<uint8_t>& frame,
                             uint32_t x,
                             uint32_t y) {
  const auto first = frame.begin() + (y * kWidth + x) * 4;
  return {first, first + 4};
}

TEST(OverlayTest, AnOpaquePictureReplacesWhatItCovers) {
  std::vector<uint8_t> frame = Filled(kWidth * kHeight, {10, 20, 30, 255});
  const std::vector<uint8_t> popup = Filled(4, {1, 2, 3, 255});
  const Overlay over{popup, 8, 2, 2, 1, 1};
  DrawOver(frame, kWidth, kHeight, over);
  EXPECT_EQ(PixelAt(frame, 1, 1), (std::vector<uint8_t>{1, 2, 3, 255}));
  EXPECT_EQ(PixelAt(frame, 2, 2), (std::vector<uint8_t>{1, 2, 3, 255}));
  EXPECT_EQ(PixelAt(frame, 0, 1), (std::vector<uint8_t>{10, 20, 30, 255}));
  EXPECT_EQ(PixelAt(frame, 3, 2), (std::vector<uint8_t>{10, 20, 30, 255}));
}

TEST(OverlayTest, AlphaLetsThePageThrough) {
  std::vector<uint8_t> frame = Filled(kWidth * kHeight, {200, 100, 0, 255});
  // Half black, and nothing at all.
  const std::vector<uint8_t> shadow = {0, 0, 0, 128, 0, 0, 0, 0};
  DrawOver(frame, kWidth, kHeight, Overlay{shadow, 8, 2, 1, 0, 0});
  EXPECT_EQ(PixelAt(frame, 0, 0), (std::vector<uint8_t>{100, 50, 0, 255}));
  EXPECT_EQ(PixelAt(frame, 1, 0), (std::vector<uint8_t>{200, 100, 0, 255}));
}

TEST(OverlayTest, APictureOutsideTheFrameIsCut) {
  std::vector<uint8_t> frame = Filled(kWidth * kHeight, {0, 0, 0, 255});
  std::vector<uint8_t> popup = Filled(9, {5, 5, 5, 255});
  popup[8 * 4] = 9;  // its last pixel
  const Overlay corner{popup, 12, 3, 3, -2, -2};
  const FrameRect part = corner.Covers(kWidth, kHeight);
  EXPECT_EQ(part.width, 1u);
  EXPECT_EQ(part.height, 1u);
  DrawOver(frame, kWidth, kHeight, corner);
  EXPECT_EQ(PixelAt(frame, 0, 0), (std::vector<uint8_t>{9, 5, 5, 255}));
  EXPECT_EQ(PixelAt(frame, 1, 0), (std::vector<uint8_t>{0, 0, 0, 255}));

  const Overlay beyond{popup, 12, 3, 3, 4, 0};
  EXPECT_EQ(beyond.Covers(kWidth, kHeight).width, 0u);
  DrawOver(frame, kWidth, kHeight, beyond);
}

}  // namespace
}  // namespace luzarix::core::frames
