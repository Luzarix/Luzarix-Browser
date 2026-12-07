// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/tracer/roles.h"
#include "luzarix/core/tracer/text.h"
#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

TEST(TracerRolesTest, ChromiumRolesBecomeAriaRoles) {
  EXPECT_EQ(AriaRoleOfChromiumRole("text_field"), "textbox");
  EXPECT_EQ(AriaRoleOfChromiumRole("check_box"), "checkbox");
  EXPECT_EQ(AriaRoleOfChromiumRole("combo_box_select"), "combobox");
  EXPECT_EQ(AriaRoleOfChromiumRole("button"), "button");
  EXPECT_EQ(AriaRoleOfChromiumRole("link"), "link");
  EXPECT_EQ(AriaRoleOfChromiumRole("none"), "");
  EXPECT_EQ(AriaRoleOfChromiumRole("unknown"), "");
}

TEST(TracerRolesTest, ImplicitRolesFollowTagAndType) {
  EXPECT_EQ(ImplicitRole("a", "", true), "link");
  EXPECT_EQ(ImplicitRole("a", "", false), "generic");
  EXPECT_EQ(ImplicitRole("input", "", false), "textbox");
  EXPECT_EQ(ImplicitRole("input", "email", false), "textbox");
  EXPECT_EQ(ImplicitRole("input", "checkbox", false), "checkbox");
  EXPECT_EQ(ImplicitRole("input", "submit", false), "button");
  EXPECT_EQ(ImplicitRole("select", "", false), "combobox");
  EXPECT_EQ(ImplicitRole("h2", "", false), "heading");
  EXPECT_EQ(ImplicitRole("div", "", false), "generic");
}

TEST(TracerTextTest, WhitespaceCollapsesAndTextIsCut) {
  EXPECT_EQ(CollapseWhitespace("  Sign \n\t in  ", 100), "Sign in");
  EXPECT_EQ(CollapseWhitespace("a\xC2\xA0\xC2\xA0" "b", 100), "a b");
  EXPECT_EQ(CollapseWhitespace("abcdef", 3), "abc");
  // Cut counts characters, not bytes: three Cyrillic letters.
  EXPECT_EQ(CollapseWhitespace("\xD0\xB2\xD1\x85\xD0\xBE\xD0\xB4", 3),
            "\xD0\xB2\xD1\x85\xD0\xBE");
}

TEST(TracerTextTest, OnlyReportedAttributes) {
  EXPECT_TRUE(IsReportedAttribute("id"));
  EXPECT_TRUE(IsReportedAttribute("data-testid"));
  EXPECT_TRUE(IsReportedAttribute("aria-label"));
  EXPECT_FALSE(IsReportedAttribute("class"));
  EXPECT_FALSE(IsReportedAttribute("style"));
  EXPECT_FALSE(IsReportedAttribute("data-id"));
}

TEST(TracerTextTest, SelectorValuesAreEscaped) {
  EXPECT_EQ(CssString("a\"b\\c"), "\"a\\\"b\\\\c\"");
  EXPECT_EQ(CssIdentifier("main-1"), "main-1");
  EXPECT_EQ(CssIdentifier("1st"), "\\31 st");
  EXPECT_EQ(CssIdentifier("a.b"), "a\\.b");
  EXPECT_EQ(XPathLiteral("plain"), "\"plain\"");
  EXPECT_EQ(XPathLiteral("say \"hi\""), "'say \"hi\"'");
  EXPECT_EQ(XPathLiteral("it's \"x\""),
            "concat(\"it's \", '\"', \"x\", '\"', \"\")");
}

}  // namespace
}  // namespace luzarix::core
