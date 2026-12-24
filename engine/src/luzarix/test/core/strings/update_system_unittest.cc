// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/strings/update_system.h"

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

DeviceModel Model(OsName name, const char* build, CpuArch arch) {
  DeviceModel model;
  model.os.name = name;
  model.os.build = build;
  model.os.arch = arch;
  return model;
}

TEST(UpdateSystemTest, WindowsKeepsTheUpdateOfTheComputer) {
  const UpdateSystem system = UpdateSystemOf(
      Model(OsName::kWindows, "26100", CpuArch::kX86_64), "10.0.26200.7462");
  EXPECT_EQ(system.os, "win");
  EXPECT_EQ(system.arch, "x64");
  EXPECT_EQ(system.platform, "Windows");
  EXPECT_EQ(system.version, "10.0.26100.7462");
  EXPECT_EQ(system.machine, "x86_64");
}

TEST(UpdateSystemTest, WindowsOnAnotherSystemIsAtItsFirstUpdate) {
  const DeviceModel model = Model(OsName::kWindows, "26100", CpuArch::kX86_64);
  EXPECT_EQ(UpdateSystemOf(model, "15.5.0").version, "10.0.26100.1");
  EXPECT_EQ(UpdateSystemOf(model, "10.0.26100").version, "10.0.26100.1");
  EXPECT_EQ(UpdateSystemOf(model, "").version, "10.0.26100.1");
}

TEST(UpdateSystemTest, MacHasItsOwnVersionAndProcessor) {
  const UpdateSystem system = UpdateSystemOf(
      Model(OsName::kMacOs, "15.5.0", CpuArch::kArm64), "10.0.26200.7462");
  EXPECT_EQ(system.os, "mac");
  EXPECT_EQ(system.arch, "arm64");
  EXPECT_EQ(system.platform, "Mac OS X");
  EXPECT_EQ(system.version, "15.5.0");
  EXPECT_EQ(system.machine, "arm64");
}

}  // namespace
}  // namespace luzarix::core
