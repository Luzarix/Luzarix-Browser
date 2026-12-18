// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/gpu/webgl_parameters.h"

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

TEST(WebGlParametersTest, FindsLimitsByNameAndEnum) {
  const WebGlParameterInfo* size = FindWebGlParameter("MAX_TEXTURE_SIZE");
  ASSERT_NE(size, nullptr);
  EXPECT_EQ(size->pname, 0x0D33u);
  EXPECT_EQ(FindWebGlParameter(0x0D33u), size);
  const WebGlParameterInfo* points =
      FindWebGlParameter("ALIASED_POINT_SIZE_RANGE");
  ASSERT_NE(points, nullptr);
  EXPECT_EQ(points->count, 2);
  EXPECT_EQ(points->first, Better::kLower);
  EXPECT_EQ(points->second, Better::kHigher);
}

TEST(WebGlParametersTest, LeavesConstantsAndFramebufferValuesOut) {
  EXPECT_EQ(FindWebGlParameter("VERSION"), nullptr);
  EXPECT_EQ(FindWebGlParameter("SAMPLES"), nullptr);
  EXPECT_EQ(FindWebGlParameter("ALPHA_BITS"), nullptr);
  EXPECT_EQ(FindWebGlParameter("MAX_CLIENT_WAIT_TIMEOUT_WEBGL"), nullptr);
  EXPECT_EQ(FindWebGlParameter(0u), nullptr);
}

TEST(WebGlParametersTest, ClaimsNeverAboveTheRealGpu) {
  EXPECT_EQ(ClaimedLimit(Better::kHigher, 8192, 16384), 8192);
  EXPECT_EQ(ClaimedLimit(Better::kHigher, 32768, 16384), 16384);
  EXPECT_EQ(ClaimedLimit(Better::kLower, 256, 64), 256);
  EXPECT_EQ(ClaimedLimit(Better::kLower, -8, -16), -8);
  EXPECT_EQ(ClaimedLimit(Better::kLower, -32, -8), -8);
  const WebGlParameterInfo* offset =
      FindWebGlParameter("UNIFORM_BUFFER_OFFSET_ALIGNMENT");
  ASSERT_NE(offset, nullptr);
  EXPECT_EQ(offset->first, Better::kLower);
}

TEST(WebGlParametersTest, ReadsPrecisionKeys) {
  uint32_t shader = 0;
  uint32_t precision = 0;
  ASSERT_TRUE(ShaderPrecisionKey("VERTEX/HIGH_FLOAT", shader, precision));
  EXPECT_EQ(shader, 0x8B31u);
  EXPECT_EQ(precision, 0x8DF2u);
  ASSERT_TRUE(ShaderPrecisionKey("FRAGMENT/LOW_INT", shader, precision));
  EXPECT_EQ(shader, 0x8B30u);
  EXPECT_EQ(precision, 0x8DF3u);
  EXPECT_FALSE(ShaderPrecisionKey("GEOMETRY/HIGH_FLOAT", shader, precision));
  EXPECT_FALSE(ShaderPrecisionKey("VERTEX", shader, precision));
}

TEST(WebGlParametersTest, LowersPrecisionToTheSet) {
  const ShaderPrecision model = {0x8B30, 0x8DF0, 15, 15, 10};
  const ShaderPrecision real = {0x8B30, 0x8DF0, 127, 127, 23};
  const ShaderPrecision claimed = ClaimedPrecision(model, real);
  EXPECT_EQ(claimed.range_min, 15);
  EXPECT_EQ(claimed.range_max, 15);
  EXPECT_EQ(claimed.precision, 10);
  const ShaderPrecision above = ClaimedPrecision(real, model);
  EXPECT_EQ(above.range_min, 15);
  EXPECT_EQ(above.precision, 10);
}

}  // namespace
}  // namespace luzarix::core
