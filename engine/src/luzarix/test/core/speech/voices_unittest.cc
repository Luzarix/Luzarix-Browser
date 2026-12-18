// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/speech/voices.h"

#include <string>
#include <vector>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

std::vector<VoiceModel> ModelVoices() {
  return {{"Microsoft Zira - English (United States)", "en-US", true, false},
          {"Microsoft David - English (United States)", "en-US", true, true},
          {"Google Deutsch", "de-DE", false, false}};
}

TEST(VoicesTest, TheDefaultVoiceComesFirstTheRestKeepTheirOrder) {
  const std::vector<VoiceModel> ordered = VoicesInChromeOrder(ModelVoices());
  ASSERT_EQ(ordered.size(), 3u);
  EXPECT_EQ(ordered[0].name, "Microsoft David - English (United States)");
  EXPECT_EQ(ordered[1].name, "Microsoft Zira - English (United States)");
  EXPECT_EQ(ordered[2].name, "Google Deutsch");
  EXPECT_TRUE(VoicesInChromeOrder({}).empty());
}

TEST(VoicesTest, AHostVoiceAndNoVoiceGoToTheHostUnchanged) {
  const std::vector<std::string> host = {
      "Microsoft David - English (United States)"};
  const SpeakRequest named{"Microsoft David - English (United States)", ""};
  EXPECT_EQ(HostVoiceFor(ModelVoices(), host, named).voice, named.voice);
  const SpeakRequest unnamed{"", "fr-FR"};
  EXPECT_EQ(HostVoiceFor(ModelVoices(), host, unnamed).lang, "fr-FR");
}

TEST(VoicesTest, AModelVoiceTheHostLacksSpeaksWithAHostVoiceOfItsLanguage) {
  const std::vector<std::string> host = {
      "Microsoft David - English (United States)"};
  const SpeakRequest chosen =
      HostVoiceFor(ModelVoices(), host, {"Google Deutsch", ""});
  EXPECT_EQ(chosen.voice, "");
  EXPECT_EQ(chosen.lang, "de-DE");
  // The utterance's own language wins.
  EXPECT_EQ(HostVoiceFor(ModelVoices(), host, {"Google Deutsch", "de-AT"}).lang,
            "de-AT");
}

TEST(VoicesTest, AnUnknownVoiceGoesToTheHostAsChromeSendsIt) {
  const SpeakRequest unknown{"No Such Voice", "en-US"};
  const SpeakRequest chosen = HostVoiceFor(ModelVoices(), {}, unknown);
  EXPECT_EQ(chosen.voice, unknown.voice);
  EXPECT_EQ(chosen.lang, unknown.lang);
}

}  // namespace
}  // namespace luzarix::core
