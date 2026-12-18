// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/screen/input_class.h"

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

TEST(InputClassTest, DesktopWithoutTouchHasOnlyAFinePointerThatHovers) {
  const InputClass input = InputClassOf(0);
  EXPECT_EQ(input.max_touch_points, 0);
  EXPECT_EQ(input.pointer_types, kPointerFine);
  EXPECT_EQ(input.hover_types, kHoverHover);
  EXPECT_EQ(input.primary_pointer, kPointerFine);
  EXPECT_EQ(input.primary_hover, kHoverHover);
}

TEST(InputClassTest, TouchScreenAddsTheCoarsePointerAndKeepsTheMousePrimary) {
  const InputClass input = InputClassOf(10);
  EXPECT_EQ(input.max_touch_points, 10);
  EXPECT_EQ(input.pointer_types, kPointerCoarse | kPointerFine);
  EXPECT_EQ(input.hover_types, kHoverHover);
  EXPECT_EQ(input.primary_pointer, kPointerFine);
  EXPECT_EQ(input.primary_hover, kHoverHover);
}

TEST(InputClassTest, TouchPointsAreLimitedAndNeverNegative) {
  EXPECT_EQ(InputClassOf(256).max_touch_points, 20);
  EXPECT_EQ(InputClassOf(-3).max_touch_points, 0);
  EXPECT_EQ(InputClassOf(-3).pointer_types, kPointerFine);
}

}  // namespace
}  // namespace luzarix::core
