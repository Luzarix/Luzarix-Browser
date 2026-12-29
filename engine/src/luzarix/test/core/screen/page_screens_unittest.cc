// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/screen/page_screens.h"

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

ScreenModel Screen(int width, int height, int left = 0, int top = 0) {
  ScreenModel screen;
  screen.width = width;
  screen.height = height;
  screen.left = left;
  screen.top = top;
  screen.avail_width = width;
  screen.avail_height = height - 48;
  return screen;
}

Monitor PrimaryMonitor(bool current) {
  return {0, 0, 1920, 1080, /*primary=*/true, current};
}

TEST(PageScreensTest, TheScreenOfTheModelStandsForTheMonitor) {
  const auto told = PageScreens({Screen(2560, 1440)}, {PrimaryMonitor(true)});
  ASSERT_EQ(told.size(), 1u);
  EXPECT_EQ(told[0].screen.width, 2560);
  EXPECT_EQ(told[0].screen.avail_height, 1392);
  EXPECT_EQ(told[0].monitor, 0u);
}

TEST(PageScreensTest, AMonitorWithoutTheWindowIsNotToldOf) {
  const auto told = PageScreens({Screen(1366, 768)},
                                {PrimaryMonitor(true), {1920, 0, 1280, 1024}});
  ASSERT_EQ(told.size(), 1u);
  EXPECT_EQ(told[0].monitor, 0u);
}

TEST(PageScreensTest, AWindowOnTheSecondMonitorIsOnAScreenThere) {
  const auto told = PageScreens(
      {Screen(1536, 864)},
      {PrimaryMonitor(false), {1920, 0, 1280, 1024, false, /*current=*/true}});
  ASSERT_EQ(told.size(), 2u);
  EXPECT_EQ(told[0].screen.left, 0);
  EXPECT_EQ(told[1].screen.left, 1920);
  EXPECT_EQ(told[1].screen.width, 1536);
  EXPECT_EQ(told[1].monitor, 1u);
}

TEST(PageScreensTest, AModelMadeAfterThisComputerFindsEachMonitor) {
  const std::vector<ScreenModel> model = {Screen(1920, 1080),
                                          Screen(1280, 1024, 1920)};
  const auto told =
      PageScreens(model, {{1920, 0, 1280, 1024, false, /*current=*/true},
                          PrimaryMonitor(false)});
  ASSERT_EQ(told.size(), 2u);
  EXPECT_EQ(told[0].screen.width, 1280);
  EXPECT_EQ(told[0].monitor, 0u);
  EXPECT_EQ(told[1].screen.width, 1920);
  EXPECT_EQ(told[1].monitor, 1u);
}

TEST(PageScreensTest, AFurtherScreenOfTheModelIsToldOf) {
  const auto told =
      PageScreens({Screen(1536, 864), Screen(1920, 1080, 1536)},
                  {PrimaryMonitor(true)});
  ASSERT_EQ(told.size(), 2u);
  EXPECT_EQ(told[1].screen.left, 1536);
  EXPECT_FALSE(told[1].monitor);
}

TEST(PageScreensTest, NothingIsToldWithoutAModel) {
  EXPECT_TRUE(PageScreens({}, {PrimaryMonitor(true)}).empty());
}

TEST(PageScreensTest, AWindowFillsTheAvailableAreaAtMost) {
  const auto largest = LargestWindow({Screen(1366, 768)}, false);
  ASSERT_TRUE(largest);
  EXPECT_EQ(largest->width, 1366);
  EXPECT_EQ(largest->height, 720);
  EXPECT_FALSE(LargestWindow({}, false));
  EXPECT_FALSE(
      LargestWindow({Screen(1366, 768), Screen(1920, 1080, 1366)}, false));
}

TEST(PageScreensTest, AFullscreenWindowFillsTheScreen) {
  const auto largest = LargestWindow({Screen(1366, 768)}, true);
  ASSERT_TRUE(largest);
  EXPECT_EQ(largest->width, 1366);
  EXPECT_EQ(largest->height, 768);
}

}  // namespace
}  // namespace luzarix::core
