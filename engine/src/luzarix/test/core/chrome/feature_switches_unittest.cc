// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/chrome/feature_switches.h"

#include <string_view>

#include "luzarix/core/chrome/launches.h"
#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

TEST(FeatureSwitchesTest, EntryNamesItsFeature) {
  EXPECT_EQ(FeatureOfEntry("FencedFrames"), "FencedFrames");
  EXPECT_EQ(FeatureOfEntry(" *Foo<Trial.Group:a/1 "), "Foo");
  EXPECT_EQ(FeatureOfEntry("Bar:param/2"), "Bar");
  EXPECT_EQ(FeatureOfEntry("  "), "");
}

TEST(FeatureSwitchesTest, LaunchesJoinAnEmptyCommandLine) {
  EXPECT_EQ(WithLaunches({}, {"GlobalPrivacyControlApi"},
                         {"FencedFrames", "FencedFramesAPIChanges"}),
            (FeatureSwitches{"GlobalPrivacyControlApi",
                             "FencedFrames,FencedFramesAPIChanges"}));
}

TEST(FeatureSwitchesTest, CommandLineKeepsWhatItNames) {
  const FeatureSwitches command_line{"FencedFrames<Study,Other",
                                     "msWebOOUI,*GlobalPrivacyControlApi"};
  EXPECT_EQ(WithLaunches(command_line, {"GlobalPrivacyControlApi", "New"},
                         {"FencedFrames", "Gone"}),
            (FeatureSwitches{"FencedFrames<Study,Other,New",
                             "msWebOOUI,*GlobalPrivacyControlApi,Gone"}));
}

TEST(FeatureSwitchesTest, ALaunchKeepsItsParameters) {
  EXPECT_EQ(WithLaunches({"Other", ""}, {"Hints:hosts/a%2Cb", "Delay:first/10s"},
                         {}),
            (FeatureSwitches{"Other,Hints:hosts/a%2Cb,Delay:first/10s", ""}));
  EXPECT_EQ(WithLaunches({"", "Hints"}, {"Hints:hosts/a%2Cb"}, {}),
            (FeatureSwitches{"", "Hints"}));
}

TEST(FeatureSwitchesTest, GeneratedLaunchesAreEntriesOfOneFeature) {
  for (const std::string_view entry : kLaunchedOn) {
    EXPECT_FALSE(FeatureOfEntry(entry).empty());
    EXPECT_EQ(entry.find_first_of(", "), std::string_view::npos) << entry;
  }
  for (const char* name : kLaunchedOff) {
    EXPECT_EQ(FeatureOfEntry(name), name);
  }
}

}  // namespace
}  // namespace luzarix::core
