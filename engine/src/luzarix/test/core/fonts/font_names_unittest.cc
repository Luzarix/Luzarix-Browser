// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/fonts/font_names.h"

#include <string>
#include <vector>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

TEST(FontNamesTest, FoldsAsciiCaseAndOuterSpaces) {
  EXPECT_EQ(FoldFontName("  Segoe UI "), "segoe ui");
  EXPECT_EQ(FoldFontName("MS PGothic"), "ms pgothic");
  EXPECT_EQ(FoldFontName("   "), "");
  // Localized names keep their characters.
  EXPECT_EQ(FoldFontName("微软雅黑"), "微软雅黑");
}

TEST(FontNamesTest, LastResortFamiliesOfBlinkOnWindows) {
  EXPECT_TRUE(IsLastResortFamily("Arial"));
  EXPECT_TRUE(IsLastResortFamily("MS UI Gothic"));
  EXPECT_TRUE(IsLastResortFamily("times new roman"));
  EXPECT_FALSE(IsLastResortFamily("Arial Narrow"));
  EXPECT_FALSE(IsLastResortFamily("Consolas"));
}

TEST(FontNamesTest, ContainsIgnoresCase) {
  const FontNameSet set({"Segoe UI", "Yu Gothic", "Calibri", "calibri"});
  EXPECT_TRUE(set.Contains("segoe ui"));
  EXPECT_TRUE(set.Contains("YU GOTHIC"));
  EXPECT_FALSE(set.Contains("Yu Gothic UI"));
  EXPECT_FALSE(set.empty());
  EXPECT_TRUE(FontNameSet({}).empty());
}

TEST(FontNamesTest, AFileIsInstalledWhenOneOfItsFacesIsListed) {
  const FontNameSet set({"Yu Gothic", "MS Gothic", "Sitka", "Segoe UI"});
  // Yu Gothic UI shares its file with Yu Gothic.
  EXPECT_TRUE(set.AllowsFile({"Yu Gothic", "Yu Gothic UI"}));
  EXPECT_TRUE(set.AllowsFile({"MS Gothic", "MS UI Gothic", "MS PGothic"}));
  // Sitka Text's typographic family is Sitka.
  EXPECT_TRUE(set.AllowsFile({"Sitka Text", "Sitka"}));
  // Segoe UI Semibold's typographic family is Segoe UI.
  EXPECT_TRUE(set.AllowsFile({"Segoe UI Semibold", "Segoe UI"}));
  // A family of its own file is not covered by a listed prefix.
  EXPECT_FALSE(set.AllowsFile({"Segoe Print"}));
  EXPECT_FALSE(set.AllowsFile({"Arial Narrow"}));
  EXPECT_FALSE(set.AllowsFile({}));
}

TEST(FontNamesTest, LastResortFilesStayInstalled) {
  const FontNameSet set({"Consolas"});
  EXPECT_TRUE(set.AllowsFile({"Arial"}));
  EXPECT_TRUE(set.AllowsFile({"Segoe UI"}));
  EXPECT_FALSE(set.AllowsFile({"Comic Sans MS"}));
}

}  // namespace
}  // namespace luzarix::core
