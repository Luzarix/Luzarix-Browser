// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/noise/client_rect_noise.h"

#include <array>
#include <cmath>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

TEST(ClientRectNoiseTest, WholeAndQuarterPixelsStay) {
  for (double value : {0.0, 100.0, 8.25, -16.5, 30.75}) {
    EXPECT_EQ(ClientRectEdge(7, value, 1.0), value);
    EXPECT_EQ(ClientRectEdge(7, value, 1.25), value);
  }
}

TEST(ClientRectNoiseTest, TextEdgesMoveByOneOrTwoUnits) {
  const double text = 117.0 + 21.0 / 64;  // an edge of layout's grid
  const double moved = ClientRectEdge(7, text, 1.0);
  const double units = std::fabs(moved - text) * 64;
  EXPECT_TRUE(std::fabs(units - 1) < 1e-9 || std::fabs(units - 2) < 1e-9);
  EXPECT_EQ(ClientRectEdge(7, text, 1.0), moved);
}

TEST(ClientRectNoiseTest, OffGridValuesStay) {
  const double transformed = 117.123456;
  EXPECT_EQ(ClientRectEdge(7, transformed, 1.0), transformed);
}

TEST(ClientRectNoiseTest, ZoomMapsCssBackToLayoutUnits) {
  // 147 layout units at a device scale factor of 1.25.
  const double css = 147.0 / 64 / 1.25;
  const double moved = ClientRectEdge(7, css, 1.25);
  EXPECT_NE(moved, css);
  const double units = (moved - css) * 64 * 1.25;
  EXPECT_NEAR(std::fabs(units), std::round(std::fabs(units)), 1e-9);
}

TEST(ClientRectNoiseTest, WholePixelMovesKeepTheStep) {
  const double edge = 40.0 + 5.0 / 64;
  EXPECT_DOUBLE_EQ(ClientRectEdge(7, edge, 1.0) - edge,
                   ClientRectEdge(7, edge + 300, 1.0) - (edge + 300));
}

TEST(ClientRectNoiseTest, KeyComesFromTheSeed) {
  std::array<uint8_t, Seed::kSize> bytes = {};
  const uint64_t first = ClientRectNoiseKey(Seed(bytes));
  EXPECT_EQ(first, ClientRectNoiseKey(Seed(bytes)));
  bytes[3] = 1;
  EXPECT_NE(first, ClientRectNoiseKey(Seed(bytes)));
}

}  // namespace
}  // namespace luzarix::core
