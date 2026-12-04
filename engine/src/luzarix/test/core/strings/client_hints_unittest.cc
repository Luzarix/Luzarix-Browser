// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/strings/client_hints.h"

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

DeviceModel Model(const char* version) {
  DeviceModel model;
  model.engine_version = version;
  model.os.build = "26100";
  return model;
}

// Known Sec-CH-UA values of released Chrome versions.
TEST(ClientHintsTest, BrandsMatchReleasedChrome) {
  EXPECT_EQ(SecChUa(BrandList(Model("120.0.6099.71"), false)),
            "\"Not_A Brand\";v=\"8\", \"Chromium\";v=\"120\", "
            "\"Google Chrome\";v=\"120\"");
  EXPECT_EQ(SecChUa(BrandList(Model("124.0.6367.60"), false)),
            "\"Chromium\";v=\"124\", \"Google Chrome\";v=\"124\", "
            "\"Not-A.Brand\";v=\"99\"");
  EXPECT_EQ(SecChUa(BrandList(Model("131.0.6778.86"), false)),
            "\"Google Chrome\";v=\"131\", \"Chromium\";v=\"131\", "
            "\"Not_A Brand\";v=\"24\"");
}

TEST(ClientHintsTest, FullVersionListCarriesTheEngineVersion) {
  const auto brands = BrandList(Model("158.0.8127.107"), true);
  ASSERT_EQ(brands.size(), 3u);
  int full = 0;
  for (const BrandVersion& entry : brands) {
    if (entry.version == "158.0.8127.107") {
      ++full;
    } else {
      EXPECT_NE(entry.version.find(".0.0.0"), std::string::npos);
    }
  }
  EXPECT_EQ(full, 2);
}

TEST(ClientHintsTest, PlatformVersionFollowsTheWindowsBuild) {
  DeviceModel model = Model("158.0.8127.107");
  EXPECT_EQ(ChPlatformVersion(model), "19.0.0");
  model.os.build = "22631";
  EXPECT_EQ(ChPlatformVersion(model), "15.0.0");
  model.os.build = "19045";
  EXPECT_EQ(ChPlatformVersion(model), "10.0.0");
  EXPECT_EQ(ChPlatform(model), "Windows");
}

TEST(ClientHintsTest, MacReportsItsVersionAndArm) {
  DeviceModel model = Model("158.0.8127.107");
  model.os.name = OsName::kMacOs;
  model.os.build = "15.5.0";
  model.os.arch = CpuArch::kArm64;
  EXPECT_EQ(ChPlatform(model), "macOS");
  EXPECT_EQ(ChPlatformVersion(model), "15.5.0");
  EXPECT_EQ(ChArch(model), "arm");
  EXPECT_EQ(ChBitness(model), "64");
}

}  // namespace
}  // namespace luzarix::core
