// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/media/protected_video.h"

#include "luzarix/core/strings/angle_renderer.h"
#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

DeviceModel Computer(const char* windows, const char* vendor,
                     uint16_t device_id) {
  DeviceModel model;
  model.os.version = windows;
  model.gpu.unmasked_vendor = AngleUnmaskedVendor(vendor);
  model.gpu.unmasked_renderer = AngleRendererD3D11(vendor, "card", device_id);
  return model;
}

TEST(ProtectedVideoTest, ReadsTheDeviceNumberOfTheRenderer) {
  EXPECT_EQ(DeviceNumberOfRenderer(
                "ANGLE (NVIDIA, NVIDIA GeForce GTX 1660 (0x00002184) "
                "Direct3D11 vs_5_0 ps_5_0, D3D11)"),
            0x2184u);
  EXPECT_EQ(DeviceNumberOfRenderer(
                "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified "
                "Version)"),
            0u);
  EXPECT_EQ(DeviceNumberOfRenderer("(0x"), 0u);
  EXPECT_EQ(DeviceNumberOfRenderer("(0x2184"), 0u);
  EXPECT_EQ(DeviceNumberOfRenderer(""), 0u);
}

TEST(ProtectedVideoTest, WindowsElevenWithAPascalCardOrNewerOffersIt) {
  EXPECT_TRUE(OffersHardwareProtectedVideo(Computer("11", "NVIDIA", 0x2184)));
  EXPECT_TRUE(OffersHardwareProtectedVideo(Computer("11", "NVIDIA", 0x1B00)));
  EXPECT_FALSE(OffersHardwareProtectedVideo(Computer("11", "NVIDIA", 0x1401)));
  EXPECT_FALSE(OffersHardwareProtectedVideo(Computer("10", "NVIDIA", 0x2184)));
}

TEST(ProtectedVideoTest, ChromesBugListLeavesPolarisOut) {
  EXPECT_FALSE(OffersHardwareProtectedVideo(Computer("11", "AMD", 0x67df)));
  EXPECT_TRUE(OffersHardwareProtectedVideo(Computer("11", "AMD", 0x73df)));
  EXPECT_TRUE(OffersHardwareProtectedVideo(Computer("11", "Intel", 0x9bc4)));
}

TEST(ProtectedVideoTest, OtherSystemsAndANativeSurfaceDoNot) {
  DeviceModel mac = Computer("15", "NVIDIA", 0x2184);
  mac.os.name = OsName::kMacOs;
  EXPECT_FALSE(OffersHardwareProtectedVideo(mac));
  DeviceModel arm = Computer("11", "NVIDIA", 0x2184);
  arm.os.arch = CpuArch::kArm64;
  EXPECT_FALSE(OffersHardwareProtectedVideo(arm));
  DeviceModel native = Computer("11", "NVIDIA", 0x2184);
  native.disabled_surfaces = {"eme"};
  EXPECT_FALSE(OffersHardwareProtectedVideo(native));
  DeviceModel unnamed = Computer("11", "NVIDIA", 0x2184);
  unnamed.gpu.unmasked_renderer.clear();
  EXPECT_FALSE(OffersHardwareProtectedVideo(unnamed));
}

}  // namespace
}  // namespace luzarix::core
