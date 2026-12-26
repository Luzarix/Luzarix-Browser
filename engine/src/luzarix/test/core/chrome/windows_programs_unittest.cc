// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/chrome/windows_programs.h"

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

TEST(WindowsProgramsTest, WindowsOwnAreTold) {
  EXPECT_TRUE(IsProgramOfWindows("ms-settings"));
  EXPECT_TRUE(IsProgramOfWindows("search-ms"));
}

TEST(WindowsProgramsTest, InstalledOnesAreNot) {
  for (const char* scheme : {"tg", "ms-word", "vscode", "steam", "ms-", ""}) {
    EXPECT_FALSE(IsProgramOfWindows(scheme)) << scheme;
  }
}

}  // namespace
}  // namespace luzarix::core
