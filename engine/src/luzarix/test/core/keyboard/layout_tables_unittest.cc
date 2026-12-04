// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/keyboard/layout_tables.h"

#include <set>
#include <string>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

TEST(LayoutTablesTest, BothLayoutsCoverTheSameKeys) {
  const KeyboardLayoutTable* en = FindLayout("en-US");
  const KeyboardLayoutTable* ru = FindLayout("ru-RU");
  ASSERT_NE(en, nullptr);
  ASSERT_NE(ru, nullptr);
  EXPECT_EQ(en->keys.size(), 47u);
  std::set<std::string_view> codes;
  for (const KeyEntry& entry : en->keys) {
    codes.insert(entry.code);
  }
  EXPECT_EQ(codes.size(), en->keys.size());
  for (const KeyEntry& entry : ru->keys) {
    EXPECT_TRUE(codes.count(entry.code)) << entry.code;
  }
  EXPECT_EQ(FindLayout("de-DE"), nullptr);
}

TEST(LayoutTablesTest, CodeToKey) {
  const KeyboardLayoutTable& en = *FindLayout("en-US");
  const KeyboardLayoutTable& ru = *FindLayout("ru-RU");
  EXPECT_EQ(LookupCode(en, "KeyQ")->key, "q");
  EXPECT_EQ(LookupCode(ru, "KeyQ")->key, "й");
  EXPECT_EQ(LookupCode(ru, "Digit3")->shift_key, "№");
  EXPECT_EQ(LookupCode(en, "Backslash")->key, "\\");
  EXPECT_FALSE(LookupCode(en, "F1").has_value());
}

TEST(LayoutTablesTest, CharacterToKey) {
  const KeyboardLayoutTable& ru = *FindLayout("ru-RU");
  const auto lower = LookupCharacter(ru, "ф");
  ASSERT_TRUE(lower.has_value());
  EXPECT_EQ(lower->entry.code, "KeyA");
  EXPECT_FALSE(lower->shift);
  const auto comma = LookupCharacter(ru, ",");
  ASSERT_TRUE(comma.has_value());
  EXPECT_EQ(comma->entry.code, "Slash");
  EXPECT_TRUE(comma->shift);
  const KeyboardLayoutTable& en = *FindLayout("en-US");
  EXPECT_EQ(LookupCharacter(en, "\"")->entry.code, "Quote");
}

}  // namespace
}  // namespace luzarix::core
