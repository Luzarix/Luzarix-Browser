// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/gpu/webgpu_limits.h"

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

TEST(WebGpuLimitsTest, AlignmentsAreBetterLower) {
  EXPECT_EQ(WebGpuLimitOrder("minUniformBufferOffsetAlignment"),
            Better::kLower);
  EXPECT_EQ(WebGpuLimitOrder("maxBufferSize"), Better::kHigher);
}

TEST(WebGpuLimitsTest, ClaimsNeverAboveTheRealAdapter) {
  EXPECT_EQ(ClaimedWebGpuLimit("maxBufferSize", 1ull << 30, 1ull << 31),
            1ull << 30);
  EXPECT_EQ(ClaimedWebGpuLimit("maxBufferSize", 1ull << 32, 1ull << 31),
            1ull << 31);
  EXPECT_EQ(ClaimedWebGpuLimit("minStorageBufferOffsetAlignment", 64, 256),
            256u);
  EXPECT_EQ(ClaimedWebGpuLimit("minStorageBufferOffsetAlignment", 256, 32),
            256u);
  EXPECT_EQ(ClaimedWebGpuLimit("maxBindGroups", 4, UINT32_MAX), UINT32_MAX);
}

TEST(WebGpuLimitsTest, RefusesWhatIsBetterThanSupported) {
  EXPECT_EQ(WebGpuLimitRefusal("maxBufferSize", 1024, 1024), std::nullopt);
  EXPECT_EQ(WebGpuLimitRefusal("maxBufferSize", 1, 1024), std::nullopt);
  EXPECT_EQ(WebGpuLimitRefusal("maxBufferSize", 1025, 1024),
            "Required limit (1025) is greater than the supported limit "
            "(1024).\n - While validating maxBufferSize\n - While validating "
            "required limits\n");
  EXPECT_EQ(WebGpuLimitRefusal("minUniformBufferOffsetAlignment", 512, 256),
            std::nullopt);
  EXPECT_EQ(WebGpuLimitRefusal("minUniformBufferOffsetAlignment", 128, 256),
            "Required limit (128) is lower than the supported limit "
            "(256).\n - While validating minUniformBufferOffsetAlignment\n"
            " - While validating required limits\n");
}

}  // namespace
}  // namespace luzarix::core
