// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/window/activation.h"

#include <vector>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core::window {
namespace {

constexpr WindowId kDesktop = 1;
constexpr WindowId kOtherDesktop = 2;
constexpr WindowId kBrowser = 10;
constexpr WindowId kBubble = 11;
constexpr WindowId kSecondBrowser = 12;
constexpr WindowId kForeign = 20;

using Windows = std::vector<WindowId>;

TEST(ActivationTest, ADesktopHasOneActiveWindow) {
  Activation activation;
  EXPECT_EQ(activation.Enter(kBrowser, kDesktop), 0u);
  EXPECT_TRUE(activation.IsActive(kBrowser));
  EXPECT_EQ(activation.Enter(kBubble, kDesktop), kBrowser);
  EXPECT_TRUE(activation.IsActive(kBubble));
  EXPECT_FALSE(activation.IsActive(kBrowser));
  // It is already.
  EXPECT_EQ(activation.Enter(kBubble, kDesktop), 0u);
  EXPECT_TRUE(activation.IsActive(kBubble));
}

TEST(ActivationTest, DesktopsKeepTheirActiveWindows) {
  Activation activation;
  activation.Enter(kBrowser, kDesktop);
  EXPECT_EQ(activation.Enter(kForeign, kOtherDesktop), 0u);
  EXPECT_TRUE(activation.IsActive(kBrowser));
  EXPECT_TRUE(activation.IsActive(kForeign));
  EXPECT_EQ(activation.After(kBrowser), Windows());
}

TEST(ActivationTest, TheLastActiveWindowIsNext) {
  Activation activation;
  activation.Enter(kBrowser, kDesktop);
  activation.Enter(kSecondBrowser, kDesktop);
  activation.Enter(kBrowser, kDesktop);
  activation.Enter(kBubble, kDesktop);
  EXPECT_EQ(activation.After(kBubble), (Windows{kBrowser, kSecondBrowser}));
  activation.Remove(kBrowser);
  EXPECT_EQ(activation.After(kBubble), Windows{kSecondBrowser});
}

TEST(ActivationTest, AWindowNeverActiveComesLast) {
  Activation activation;
  activation.Add(kBubble, kDesktop);
  activation.Enter(kBrowser, kDesktop);
  activation.Enter(kSecondBrowser, kDesktop);
  EXPECT_FALSE(activation.IsActive(kBubble));
  EXPECT_EQ(activation.After(kSecondBrowser), (Windows{kBrowser, kBubble}));
  // Known already: nothing changes.
  activation.Add(kSecondBrowser, kDesktop);
  EXPECT_TRUE(activation.IsActive(kSecondBrowser));
}

TEST(ActivationTest, ADesktopMayHaveNoActiveWindow) {
  Activation activation;
  activation.Enter(kBrowser, kDesktop);
  activation.Leave(kBrowser);
  EXPECT_FALSE(activation.IsActive(kBrowser));
  EXPECT_EQ(activation.Enter(kBubble, kDesktop), 0u);
  activation.Remove(kBubble);
  EXPECT_FALSE(activation.IsActive(kBubble));
  EXPECT_EQ(activation.After(kBubble), Windows());
}

}  // namespace
}  // namespace luzarix::core::window
