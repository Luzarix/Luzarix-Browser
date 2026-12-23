// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/gpu/driver_filtering.h"

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

// D3D11_FILTER values.
constexpr uint32_t kPoint = 0x00;
constexpr uint32_t kPointMipLinear = 0x01;
constexpr uint32_t kMinPointMagLinear = 0x04;
constexpr uint32_t kMinLinearMagPoint = 0x10;
constexpr uint32_t kLinearMipPoint = 0x14;
constexpr uint32_t kLinear = 0x15;
constexpr uint32_t kAnisotropic = 0x55;
constexpr uint32_t kComparisonLinear = 0x95;
constexpr uint32_t kComparisonAnisotropic = 0xd5;
constexpr uint32_t kMinimumLinear = 0x115;

TEST(DriverFilteringTest, LevelsOfTheControlPanel) {
  EXPECT_EQ(AnisotropyLevel("2"), 2);
  EXPECT_EQ(AnisotropyLevel("4"), 4);
  EXPECT_EQ(AnisotropyLevel("8"), 8);
  EXPECT_EQ(AnisotropyLevel("16"), 16);
  for (const char* other : {"", "0", "1", "3", "x8", "8 ", "32", "off"}) {
    EXPECT_EQ(AnisotropyLevel(other), 0) << other;
  }
}

TEST(DriverFilteringTest, LinearSamplersBecomeAnisotropic) {
  for (const int level : {2, 4, 8, 16}) {
    const SamplerFilter forced{kAnisotropic, static_cast<uint32_t>(level)};
    EXPECT_EQ(ForceAnisotropy({kLinear, 1}, level), forced);
    EXPECT_EQ(ForceAnisotropy({kLinearMipPoint, 1}, level), forced);
    // The level replaces the one a page asks for, lower or higher.
    EXPECT_EQ(ForceAnisotropy({kAnisotropic, 2}, level), forced);
    EXPECT_EQ(ForceAnisotropy({kAnisotropic, 16}, level), forced);
  }
}

TEST(DriverFilteringTest, OtherSamplersStay) {
  for (const uint32_t filter :
       {kPoint, kPointMipLinear, kMinPointMagLinear, kMinLinearMagPoint,
        kComparisonLinear, kComparisonAnisotropic, kMinimumLinear}) {
    const SamplerFilter asked{filter, 1};
    EXPECT_EQ(ForceAnisotropy(asked, 16), asked) << filter;
  }
}

TEST(DriverFilteringTest, ApplicationControlledChangesNothing) {
  for (const SamplerFilter asked :
       {SamplerFilter{kLinear, 1}, SamplerFilter{kAnisotropic, 4},
        SamplerFilter{kPoint, 0}}) {
    EXPECT_EQ(ForceAnisotropy(asked, 0), asked);
  }
}

}  // namespace
}  // namespace luzarix::core
