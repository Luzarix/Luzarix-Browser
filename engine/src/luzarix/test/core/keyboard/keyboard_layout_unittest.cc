// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/keyboard/keyboard_layout.h"

#include <optional>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

// Two keys of the French layout: a dead circumflex and an AltGr at sign.
KeyboardLayout French() {
  KeyboardLayout layout;
  layout.keys = {
      {"BracketLeft", 0xDD, {u'^', u'\u00A8'}, {true, true}},
      {"Digit0", 0x30, {u'\u00E0', u'0', u'@'}, {}},
  };
  layout.compositions = {{u'^', u'e', u'\u00EA'}, {u'^', u' ', u'^'}};
  return layout;
}

TEST(KeyboardLayoutTest, TheAmericanLayoutIsWhole) {
  const KeyboardLayout& layout = AmericanLayout();
  EXPECT_EQ(layout.keys.size(), 48u);
  EXPECT_EQ(layout.shown.size(), layout.keys.size());
  EXPECT_FALSE(UsesAltGraph(layout));
  ASSERT_NE(FindKey(layout, "KeyQ"), nullptr);
  EXPECT_EQ(FindKey(layout, "KeyQ")->types[0], u'q');
  EXPECT_EQ(FindKey(layout, "KeyQ")->windows_key, 'Q');
  EXPECT_EQ(FindKey(layout, "F1"), nullptr);
}

TEST(KeyboardLayoutTest, CharactersAreFoundOnTheirLevel) {
  const std::optional<KeyForCharacter> quote =
      FindCharacter(AmericanLayout(), u'"');
  ASSERT_TRUE(quote.has_value());
  EXPECT_EQ(quote->code, "Quote");
  EXPECT_EQ(quote->level, kShiftLevel);
  const KeyboardLayout french = French();
  const std::optional<KeyForCharacter> at = FindCharacter(french, u'@');
  ASSERT_TRUE(at.has_value());
  EXPECT_EQ(at->level, kAltGraphLevel);
  EXPECT_TRUE(UsesAltGraph(french));
  // A dead key does not type its accent by itself.
  EXPECT_FALSE(FindCharacter(french, u'^').has_value());
}

TEST(KeyboardLayoutTest, AccentsCompose) {
  const KeyboardLayout french = French();
  EXPECT_EQ(Compose(french, u'^', u'e'), u'\u00EA');
  EXPECT_EQ(Compose(french, u'^', u' '), u'^');
  EXPECT_EQ(Compose(french, u'^', u'x'), 0);
}

}  // namespace
}  // namespace luzarix::core
