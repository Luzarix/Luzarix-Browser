// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/network/request_rules.h"

#include <string>
#include <string_view>
#include <vector>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

TEST(RequestRulesTest, AStarStandsForAnyText) {
  const std::string_view url = "https://ads.example.com/banner/1.png?x=a*b";
  EXPECT_TRUE(UrlMatches("*", url));
  EXPECT_TRUE(UrlMatches("*://ads.example.com/*", url));
  EXPECT_TRUE(UrlMatches("*banner*.png*", url));
  EXPECT_TRUE(UrlMatches("https://ads.example.com/banner/1.png?x=a*b", url));
  EXPECT_TRUE(UrlMatches("**example**", url));
  EXPECT_FALSE(UrlMatches("*.png", url));
  EXPECT_FALSE(UrlMatches("ads.example.com", url));
  EXPECT_FALSE(UrlMatches("https://ADS.example.com/*", url));
  EXPECT_FALSE(UrlMatches("", url));
  EXPECT_TRUE(UrlMatches("", ""));
  EXPECT_TRUE(UrlMatches("*", ""));
}

TEST(RequestRulesTest, AStarTakesMoreWhenTheRestDoesNotFit) {
  EXPECT_TRUE(UrlMatches("*ab", "aab"));
  EXPECT_TRUE(UrlMatches("a*bc*d", "abbcxbcd"));
  EXPECT_FALSE(UrlMatches("a*bc*d", "abbcxbce"));
}

TEST(RequestRulesTest, TheFirstMatchWins) {
  std::vector<RequestRule> rules(3);
  rules[0].url_pattern = "*/allowed/*";
  rules[0].headers = {{"X-Seen", "1"}};
  rules[1].url_pattern = "https://example.com/*";
  rules[1].block = true;
  rules[2].url_pattern = "*";
  EXPECT_EQ(&rules[0],
            FindRequestRule(rules, "https://example.com/allowed/a.js"));
  EXPECT_EQ(&rules[1], FindRequestRule(rules, "https://example.com/a.js"));
  EXPECT_EQ(&rules[2], FindRequestRule(rules, "https://example.org/"));
  rules.pop_back();
  EXPECT_EQ(nullptr, FindRequestRule(rules, "https://example.org/"));
}

TEST(RequestRulesTest, HeadersAreWhatHttpAllows) {
  EXPECT_TRUE(IsValidHeader("X-Token", "a b; c=\"d\""));
  EXPECT_TRUE(IsValidHeader("Referer", ""));
  EXPECT_FALSE(IsValidHeader("", "a"));
  EXPECT_FALSE(IsValidHeader("X Token", "a"));
  EXPECT_FALSE(IsValidHeader("X:Token", "a"));
  EXPECT_FALSE(IsValidHeader("X-Token", "a\r\nHost: b"));
  EXPECT_FALSE(IsValidHeader("X-Token", std::string_view("a\0b", 3)));
}

}  // namespace
}  // namespace luzarix::core
