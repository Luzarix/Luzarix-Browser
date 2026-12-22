// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/ai/on_device_model.h"

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

DeviceModel Device(int vram_mb, int memory_gb, int cores) {
  DeviceModel model;
  model.gpu.vram_mb = vram_mb;
  model.memory_gb = memory_gb;
  model.cpu_cores = cores;
  return model;
}

TEST(OnDeviceModelTest, GpuWithMoreThanFourGibibytesIsEligible) {
  EXPECT_TRUE(OnDeviceModelEligible(Device(6144, 8, 4)));
  EXPECT_TRUE(OnDeviceModelEligible(Device(4097, 4, 2)));
  EXPECT_FALSE(OnDeviceModelEligible(Device(4096, 8, 4)));
}

TEST(OnDeviceModelTest, CpuNeedsSixteenGigabytesAndFourProcessors) {
  EXPECT_TRUE(OnDeviceModelEligible(Device(0, 16, 4)));
  EXPECT_TRUE(OnDeviceModelEligible(Device(2048, 32, 12)));
  EXPECT_FALSE(OnDeviceModelEligible(Device(0, 12, 8)));
  EXPECT_FALSE(OnDeviceModelEligible(Device(0, 16, 2)));
}

TEST(OnDeviceModelTest, CpuPathNeedsSixtyFourBits) {
  DeviceModel model = Device(0, 16, 8);
  model.os.bitness = 32;
  EXPECT_FALSE(OnDeviceModelEligible(model));
}

TEST(OnDeviceModelTest, DownloadGrowsThenStallsPerProfile) {
  const std::array<uint8_t, 32> first = {};
  std::array<uint8_t, 32> second = {};
  second[0] = 1;
  EXPECT_EQ(OnDeviceModelDownloadedShare(first, 0), 0);
  const double early = OnDeviceModelDownloadedShare(first, 1);
  EXPECT_GT(early, 0);
  EXPECT_LT(early, 0.01);
  EXPECT_GE(OnDeviceModelDownloadedShare(first, 2),
            OnDeviceModelDownloadedShare(first, 1));
  const double stalled = OnDeviceModelDownloadedShare(first, 1e6);
  EXPECT_GE(stalled, 0.04);
  EXPECT_LE(stalled, 0.6);
  EXPECT_EQ(stalled, OnDeviceModelDownloadedShare(first, 2e6));
  EXPECT_NE(stalled, OnDeviceModelDownloadedShare(second, 1e6));
}

}  // namespace
}  // namespace luzarix::core
