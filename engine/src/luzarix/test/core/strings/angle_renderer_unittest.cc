// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/strings/angle_renderer.h"

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

TEST(AngleRendererTest, Direct3D11Format) {
  EXPECT_EQ(AngleRendererD3D11("NVIDIA", "NVIDIA GeForce RTX 3060", 0x2504),
            "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 (0x00002504) Direct3D11 "
            "vs_5_0 ps_5_0, D3D11)");
}

TEST(AngleRendererTest, MetalFormat) {
  EXPECT_EQ(AngleRendererMetal("Apple M2"),
            "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified "
            "Version)");
  EXPECT_EQ(AngleUnmaskedVendor("Apple"), "Google Inc. (Apple)");
}

}  // namespace
}  // namespace luzarix::core
