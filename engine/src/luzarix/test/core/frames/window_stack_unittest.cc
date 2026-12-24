// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/frames/window_stack.h"

#include <cstddef>
#include <optional>
#include <vector>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core::frames {
namespace {

// The page: under the toolbar of a window at (100, 50).
constexpr WindowPlace kPage{100, 137, 1000, 600};

TEST(WindowStackTest, AWindowIsPlacedAgainstThePage) {
  EXPECT_EQ(PlaceInFrame({500, 437, 300, 200}, kPage, 1000),
            (WindowPlace{400, 300, 300, 200}));
}

TEST(WindowStackTest, AFrameHasThePixelsOfItsScale) {
  // 125 %: 41 DIPs are 51.25 pixels, the last one is not whole.
  EXPECT_EQ(PlaceInFrame({110, 147, 41, 40}, kPage, 1250),
            (WindowPlace{13, 13, 52, 50}));
  // A frame scaled down to a half.
  EXPECT_EQ(PlaceInFrame({200, 237, 100, 50}, kPage, 500),
            (WindowPlace{50, 50, 50, 25}));
}

TEST(WindowStackTest, AWindowOfTheToolbarHangsOverThePage) {
  EXPECT_EQ(PlaceInFrame({900, 120, 300, 200}, kPage, 1000),
            (WindowPlace{800, -17, 300, 200}));
}

TEST(WindowStackTest, AWindowBesideThePageIsNotInTheFrame) {
  EXPECT_EQ(PlaceInFrame({100, 60, 300, 77}, kPage, 1000), std::nullopt);
  EXPECT_EQ(PlaceInFrame({1100, 200, 50, 50}, kPage, 1000), std::nullopt);
  EXPECT_EQ(PlaceInFrame({300, 300, 0, 50}, kPage, 1000), std::nullopt);
  EXPECT_EQ(PlaceInFrame({300, 300, 50, 50}, {}, 1000), std::nullopt);
  EXPECT_EQ(PlaceInFrame({300, 300, 50, 50}, kPage, 0), std::nullopt);
}

TEST(WindowStackTest, AHigherLevelThenAYoungerWindowIsInFront) {
  const std::vector<int> levels = {3, 0, 1, 0, 1};
  EXPECT_EQ(StackingOrder(levels), (std::vector<size_t>{1, 3, 2, 4, 0}));
  EXPECT_TRUE(StackingOrder({}).empty());
}

TEST(WindowStackTest, APointerReachesTheWindowInFront) {
  const std::vector<WindowPlace> windows = {{10, 10, 100, 100},
                                            {60, 60, 100, 100}};
  EXPECT_EQ(TopmostAt(windows, 20, 20), 0u);
  EXPECT_EQ(TopmostAt(windows, 70, 70), 1u);
  EXPECT_EQ(TopmostAt(windows, 159, 159), 1u);
  // The right and bottom edges belong to what is beside.
  EXPECT_EQ(TopmostAt(windows, 160, 100), std::nullopt);
  EXPECT_EQ(TopmostAt({}, 1, 1), std::nullopt);
}

}  // namespace
}  // namespace luzarix::core::frames
