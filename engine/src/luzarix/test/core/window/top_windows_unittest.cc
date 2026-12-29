// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/window/top_windows.h"

#include <functional>
#include <map>
#include <string>
#include <utility>
#include <vector>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core::window {
namespace {

constexpr WindowId kProfile = 1;
constexpr WindowId kOtherProfile = 2;
constexpr WindowId kBrowser = 10;
constexpr WindowId kBubble = 11;
constexpr WindowId kSecondBrowser = 12;
constexpr WindowId kForeign = 20;

using Story = std::vector<std::string>;

WindowId OwnerOf(WindowId window) {
  return window == kBubble ? kBrowser : 0;
}

WindowId ProfileOf(WindowId window) {
  static const std::map<WindowId, WindowId> kProfiles = {
      {kBrowser, kProfile},
      {kSecondBrowser, kProfile},
      {kForeign, kOtherProfile}};
  const auto found = kProfiles.find(window);
  return found == kProfiles.end() ? 0 : found->second;
}

class FakeWindow : public TopWindow {
 public:
  FakeWindow(WindowId handle, std::string name, Story& story)
      : handle_(handle), name_(std::move(name)), story_(story) {}

  WindowId Handle() const override { return handle_; }
  bool MayBeActive() const override { return visible; }
  bool IsActiveOnDesktop() const override { return on_desktop; }
  void TellActive(bool active) override {
    story_.push_back(name_ + (active ? " active" : " not active"));
    if (!active && when_left) {
      when_left();
    }
  }
  void TellAttended(bool attended) override {
    story_.push_back(name_ + (attended ? " in sight" : " as it is"));
  }

  bool visible = true;
  bool on_desktop = false;
  std::function<void()> when_left;

 private:
  const WindowId handle_;
  const std::string name_;
  Story& story_;
};

class TopWindowsTest : public testing::Test {
 protected:
  explicit TopWindowsTest(bool shown = true) : windows_(shown, &OwnerOf) {
    windows_.SetDesktopFinder(&ProfileOf);
  }

  Story Told() { return std::exchange(story_, Story()); }

  Story story_;
  FakeWindow browser_{kBrowser, "browser", story_};
  FakeWindow bubble_{kBubble, "bubble", story_};
  FakeWindow second_{kSecondBrowser, "second", story_};
  FakeWindow foreign_{kForeign, "foreign", story_};
  TopWindows windows_;
};

class OffscreenWindowsTest : public TopWindowsTest {
 protected:
  OffscreenWindowsTest() : TopWindowsTest(/*shown=*/false) {}
};

TEST_F(OffscreenWindowsTest, OneWindowOfAProfileIsActive) {
  windows_.Activate(browser_);
  windows_.Activate(bubble_);
  EXPECT_EQ(Told(),
            (Story{"browser active", "browser not active", "bubble active"}));
  // Another profile has a desktop of its own.
  windows_.Activate(foreign_);
  EXPECT_EQ(Told(), Story{"foreign active"});
  EXPECT_TRUE(windows_.IsActive(kBubble));
  EXPECT_TRUE(windows_.HasActive(kBrowser));
}

TEST_F(OffscreenWindowsTest, TheOwnerIsNextWhenAWindowCloses) {
  windows_.Activate(browser_);
  windows_.Activate(second_);
  windows_.Activate(bubble_);
  Told();
  windows_.Close(bubble_);
  EXPECT_EQ(Told(), (Story{"bubble not active", "browser active"}));
  windows_.Remove(bubble_);
  // What it owns goes with a window, and a hidden one does not get active.
  second_.visible = false;
  windows_.Close(browser_);
  EXPECT_EQ(Told(), Story{"browser not active"});
}

TEST_F(OffscreenWindowsTest, AHiddenWindowLeavesLater) {
  windows_.Activate(second_);
  windows_.Activate(browser_);
  Told();
  windows_.LeaveIfHidden(kBrowser);
  EXPECT_EQ(Told(), Story());
  browser_.visible = false;
  windows_.LeaveIfHidden(kBrowser);
  EXPECT_EQ(Told(), (Story{"browser not active", "second active"}));
}

TEST_F(OffscreenWindowsTest, TheOneThatWasActiveMayTakeTheOtherAway) {
  windows_.Activate(bubble_);
  bubble_.when_left = [this] { windows_.Remove(browser_); };
  Told();
  windows_.Activate(browser_);
  EXPECT_EQ(Told(), Story{"bubble not active"});
}

TEST_F(OffscreenWindowsTest, NoPersonWorksThere) {
  windows_.Activate(browser_);
  windows_.PersonActs(kBrowser);
  EXPECT_TRUE(windows_.IsAttended(kBrowser));
  EXPECT_EQ(Told(), Story{"browser active"});
}

TEST_F(TopWindowsTest, AnotherProgramInFrontDoesNotMatterToAProgram) {
  windows_.Add(browser_);
  windows_.Activate(browser_);
  EXPECT_EQ(Told(), (Story{"browser in sight", "browser active"}));
  EXPECT_FALSE(windows_.FollowDesktop(browser_, false));
  EXPECT_TRUE(windows_.IsActive(kBrowser));
  EXPECT_FALSE(windows_.FollowDesktop(browser_, true));
  EXPECT_EQ(Told(), Story());
  // A person activates another window of the profile.
  EXPECT_FALSE(windows_.FollowDesktop(second_, true));
  EXPECT_EQ(Told(),
            (Story{"second in sight", "browser not active", "second active"}));
}

TEST_F(TopWindowsTest, APersonSeesTheDesktopAsItIs) {
  windows_.Activate(browser_);
  windows_.Activate(second_);
  Told();
  // The press activates its window before it arrives.
  browser_.on_desktop = true;
  windows_.FollowDesktop(browser_, true);
  EXPECT_EQ(Told(), (Story{"second not active", "browser active"}));
  windows_.PersonActs(kBrowser);
  EXPECT_EQ(Told(), (Story{"browser as it is", "second as it is"}));
  windows_.PersonActs(kBrowser);
  EXPECT_EQ(Told(), Story());
  EXPECT_FALSE(windows_.IsAttended(kSecondBrowser));
  EXPECT_TRUE(windows_.IsAttended(kForeign));
  // From now on the browser hears it from the desktop.
  EXPECT_TRUE(windows_.FollowDesktop(browser_, false));
  EXPECT_FALSE(windows_.HasActive(kBrowser));
}

TEST_F(TopWindowsTest, ATouchedWindowIsAboutToGetActive) {
  windows_.Activate(browser_);
  Told();
  windows_.PersonActs(kBrowser);
  EXPECT_EQ(Told(), Story{"browser as it is"});
  EXPECT_TRUE(windows_.IsActive(kBrowser));
}

TEST_F(TopWindowsTest, AWindowThePersonLeftIsNoLongerActive) {
  windows_.Activate(browser_);
  windows_.Add(second_);
  Told();
  // Pressed without getting active, as a menu is.
  windows_.PersonActs(kSecondBrowser);
  EXPECT_EQ(Told(), (Story{"browser not active", "browser as it is",
                           "second as it is"}));
}

TEST_F(TopWindowsTest, AProgramComesBackToAWindow) {
  windows_.Activate(browser_);
  browser_.on_desktop = true;
  windows_.PersonActs(kBrowser);
  browser_.on_desktop = false;
  windows_.FollowDesktop(browser_, false);
  Told();
  windows_.ProgramActs(kBrowser);
  EXPECT_EQ(Told(), Story{"browser in sight"});
  EXPECT_FALSE(windows_.HasActive(kBrowser));
  windows_.Activate(browser_);
  EXPECT_EQ(Told(), Story{"browser active"});
  windows_.ProgramActs(kBrowser);
  EXPECT_EQ(Told(), Story());
}

TEST_F(TopWindowsTest, ThePointerIsTheProgramsUntilAPersonPresses) {
  windows_.Add(browser_);
  windows_.ProgramActs(kBrowser);
  EXPECT_FALSE(windows_.HasProgramsPointer(kBrowser));
  windows_.ProgramPoints(kBrowser);
  EXPECT_TRUE(windows_.HasProgramsPointer(kSecondBrowser));
  EXPECT_FALSE(windows_.HasProgramsPointer(kForeign));
  windows_.PersonActs(kBrowser);
  EXPECT_FALSE(windows_.HasProgramsPointer(kBrowser));
  windows_.ProgramPoints(kBrowser);
  EXPECT_TRUE(windows_.IsAttended(kBrowser));
  EXPECT_TRUE(windows_.HasProgramsPointer(kBrowser));
}

TEST_F(TopWindowsTest, WhatAProgramOpensStaysWithItsWindow) {
  // The first window of a profile opens in front.
  EXPECT_EQ(windows_.OpensOver(kBrowser), 0);
  windows_.Activate(browser_);
  EXPECT_EQ(windows_.OpensOver(kBubble), kBrowser);
  EXPECT_EQ(windows_.OpensOver(kSecondBrowser), kBrowser);
  EXPECT_EQ(windows_.OpensOver(kForeign), 0);
  EXPECT_TRUE(windows_.AreOfOneDesktop(kBubble, kSecondBrowser));
  EXPECT_FALSE(windows_.AreOfOneDesktop(kBrowser, kForeign));
  windows_.PersonActs(kBrowser);
  EXPECT_EQ(windows_.OpensOver(kBubble), 0);
}

TEST_F(OffscreenWindowsTest, NothingOpensOnADesktop) {
  windows_.Activate(browser_);
  EXPECT_EQ(windows_.OpensOver(kBubble), 0);
}

TEST_F(TopWindowsTest, AWindowOpenedForAPersonFollowsTheDesktop) {
  windows_.Add(browser_);
  windows_.PersonActs(kBrowser);
  Told();
  windows_.Add(second_);
  EXPECT_EQ(Told(), Story());
}

}  // namespace
}  // namespace luzarix::core::window
