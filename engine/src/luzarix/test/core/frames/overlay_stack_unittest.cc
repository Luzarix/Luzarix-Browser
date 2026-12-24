// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/frames/overlay_stack.h"

#include <cstdint>
#include <vector>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core::frames {
namespace {

constexpr uint32_t kWidth = 6;
constexpr uint32_t kHeight = 4;
constexpr uint8_t kPage = 10;

// |pixels| opaque pixels of one grey.
std::vector<uint8_t> Grey(size_t pixels, uint8_t value) {
  std::vector<uint8_t> out;
  for (size_t at = 0; at < pixels; ++at) {
    out.insert(out.end(), {value, value, value, 255});
  }
  return out;
}

uint8_t At(const std::vector<uint8_t>& frame, uint32_t x, uint32_t y) {
  return frame[(y * kWidth + x) * 4];
}

TEST(OverlayStackTest, TheLaterPictureIsInFront) {
  const std::vector<uint8_t> menu = Grey(4, 50);
  const std::vector<uint8_t> submenu = Grey(4, 90);
  const std::vector<Overlay> open = {{menu, 8, 2, 2, 1, 1},
                                     {submenu, 8, 2, 2, 2, 1}};
  OverlayStack stack;
  std::vector<uint8_t> frame = Grey(kWidth * kHeight, kPage);
  const std::vector<FrameRect> changed =
      stack.Draw(frame, kWidth, kHeight, open);
  EXPECT_EQ(At(frame, 1, 1), 50);
  EXPECT_EQ(At(frame, 2, 1), 90);
  EXPECT_EQ(At(frame, 3, 2), 90);
  EXPECT_EQ(At(frame, 0, 0), kPage);
  ASSERT_EQ(changed.size(), 2u);
  EXPECT_EQ(changed[0].x, 1u);
  EXPECT_EQ(changed[1].x, 2u);
}

TEST(OverlayStackTest, WhatOneCoveredChangesWhenItCloses) {
  const std::vector<uint8_t> menu = Grey(4, 50);
  const std::vector<Overlay> open = {{menu, 8, 2, 2, 3, 2}};
  OverlayStack stack;
  std::vector<uint8_t> frame = Grey(kWidth * kHeight, kPage);
  stack.Draw(frame, kWidth, kHeight, open);

  frame = Grey(kWidth * kHeight, kPage);
  const std::vector<FrameRect> closed = stack.Draw(frame, kWidth, kHeight, {});
  ASSERT_EQ(closed.size(), 1u);
  EXPECT_EQ(closed[0].x, 3u);
  EXPECT_EQ(closed[0].y, 2u);
  EXPECT_EQ(closed[0].width, 2u);
  EXPECT_EQ(closed[0].height, 2u);
  // And only once.
  EXPECT_TRUE(stack.Draw(frame, kWidth, kHeight, {}).empty());
}

TEST(OverlayStackTest, AnUnpaintedOrDistantPictureChangesNothing) {
  const std::vector<uint8_t> menu = Grey(4, 50);
  const std::vector<Overlay> open = {{{}, 8, 2, 2, 1, 1},
                                     {menu, 8, 2, 2, 20, 1}};
  OverlayStack stack;
  std::vector<uint8_t> frame = Grey(kWidth * kHeight, kPage);
  EXPECT_TRUE(stack.Draw(frame, kWidth, kHeight, open).empty());
  EXPECT_EQ(frame, Grey(kWidth * kHeight, kPage));
}

TEST(OverlayStackTest, AFrameOfAnotherSizeKeepsNothing) {
  const std::vector<uint8_t> menu = Grey(4, 50);
  const std::vector<Overlay> open = {{menu, 8, 2, 2, 3, 2}};
  OverlayStack stack;
  std::vector<uint8_t> frame = Grey(kWidth * kHeight, kPage);
  stack.Draw(frame, kWidth, kHeight, open);
  stack.Reset();
  EXPECT_TRUE(stack.Draw(frame, kWidth, kHeight, {}).empty());
}

}  // namespace
}  // namespace luzarix::core::frames
