// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/device_model.h"

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

TEST(DeviceModelTest, DeviceMemoryRoundsToPowersOfTwoFromTwoToThirtyTwo) {
  EXPECT_DOUBLE_EQ(NavigatorDeviceMemory(1), 2.0);
  EXPECT_DOUBLE_EQ(NavigatorDeviceMemory(2), 2.0);
  EXPECT_DOUBLE_EQ(NavigatorDeviceMemory(3), 2.0);
  EXPECT_DOUBLE_EQ(NavigatorDeviceMemory(4), 4.0);
  EXPECT_DOUBLE_EQ(NavigatorDeviceMemory(6), 4.0);
  EXPECT_DOUBLE_EQ(NavigatorDeviceMemory(7), 8.0);
  EXPECT_DOUBLE_EQ(NavigatorDeviceMemory(12), 8.0);
  EXPECT_DOUBLE_EQ(NavigatorDeviceMemory(24), 16.0);
  EXPECT_DOUBLE_EQ(NavigatorDeviceMemory(32), 32.0);
  EXPECT_DOUBLE_EQ(NavigatorDeviceMemory(64), 32.0);
  EXPECT_DOUBLE_EQ(NavigatorDeviceMemory(0), 2.0);
}

TEST(DeviceModelTest, EngineMajorVersion) {
  DeviceModel model;
  model.engine_version = "158.0.8127.107";
  EXPECT_EQ(EngineMajorVersion(model), 158);
  model.engine_version = "x.1";
  EXPECT_EQ(EngineMajorVersion(model), 0);
  model.engine_version = "";
  EXPECT_EQ(EngineMajorVersion(model), 0);
}

TEST(DeviceModelTest, HardwareConcurrencyIsAtLeastOne) {
  DeviceModel model;
  EXPECT_EQ(NavigatorHardwareConcurrency(model), 1);
  model.cpu_cores = 12;
  EXPECT_EQ(NavigatorHardwareConcurrency(model), 12);
}

TEST(DeviceModelTest, HostAnisotropyIsTheDriversUnlessWebGlIsNative) {
  DeviceModel model;
  EXPECT_EQ(HostAnisotropy(model), 0);
  model.graphics_driver.anisotropic_filtering = 8;
  EXPECT_EQ(HostAnisotropy(model), 8);
  model.disabled_surfaces = {"webgl"};
  EXPECT_EQ(HostAnisotropy(model), 0);
}

TEST(DeviceModelTest, DisabledSurfacesStayNative) {
  DeviceModel model;
  EXPECT_TRUE(SurfaceOn(model, "canvas"));
  model.disabled_surfaces = {"webgl", "canvas"};
  EXPECT_FALSE(SurfaceOn(model, "canvas"));
  EXPECT_TRUE(SurfaceOn(model, "timezone"));
}

}  // namespace
}  // namespace luzarix::core
