// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/media/media_devices.h"

#include <string>
#include <vector>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

TEST(MediaDevicesTest, CountsFollowTheKinds) {
  const MediaDevicesModel model{.cameras = 0, .microphones = 2, .speakers = 1};
  EXPECT_EQ(ModelDeviceCount(model, MediaDeviceKind::kVideoInput), 0);
  EXPECT_EQ(ModelDeviceCount(model, MediaDeviceKind::kAudioInput), 2);
  EXPECT_EQ(ModelDeviceCount(model, MediaDeviceKind::kAudioOutput), 1);
}

TEST(MediaDevicesTest, BeforePermissionTheOneEntryStaysWhileTheKindDoes) {
  EXPECT_EQ(KeptMediaDevices({""}, 1), std::vector<bool>({true}));
  EXPECT_EQ(KeptMediaDevices({""}, 0), std::vector<bool>({false}));
}

TEST(MediaDevicesTest, AfterPermissionTheFirstDevicesAndTheirAliasesStay) {
  const std::vector<std::string> ids = {"default", "communications", "a", "b",
                                        "c"};
  EXPECT_EQ(KeptMediaDevices(ids, 2),
            std::vector<bool>({true, true, true, true, false}));
  EXPECT_EQ(KeptMediaDevices(ids, 0),
            std::vector<bool>({false, false, false, false, false}));
  // Never more than the host has.
  EXPECT_EQ(KeptMediaDevices({"a"}, 3), std::vector<bool>({true}));
}

}  // namespace
}  // namespace luzarix::core
