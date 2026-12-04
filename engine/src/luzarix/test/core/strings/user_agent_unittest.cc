// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/strings/user_agent.h"

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

DeviceModel Model(OsName os) {
  DeviceModel model;
  model.os.name = os;
  model.engine_version = "158.0.8127.107";
  return model;
}

TEST(UserAgentTest, WindowsIsReduced) {
  EXPECT_EQ(UserAgent(Model(OsName::kWindows)),
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 "
            "(KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36");
  EXPECT_EQ(NavigatorPlatform(Model(OsName::kWindows)), "Win32");
}

TEST(UserAgentTest, MacIsFrozenEvenOnAppleSilicon) {
  DeviceModel model = Model(OsName::kMacOs);
  model.os.arch = CpuArch::kArm64;
  EXPECT_EQ(UserAgent(model),
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) "
            "AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 "
            "Safari/537.36");
  EXPECT_EQ(NavigatorPlatform(model), "MacIntel");
}

TEST(UserAgentTest, AppVersionDropsTheMozillaPrefix) {
  const DeviceModel model = Model(OsName::kWindows);
  EXPECT_EQ("Mozilla/" + AppVersion(model), UserAgent(model));
  EXPECT_EQ(NavigatorVendor(), "Google Inc.");
}

}  // namespace
}  // namespace luzarix::core
