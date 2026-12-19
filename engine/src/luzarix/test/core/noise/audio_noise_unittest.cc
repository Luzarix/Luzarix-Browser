// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/noise/audio_noise.h"

#include <array>
#include <cmath>
#include <limits>
#include <vector>

#include "luzarix/core/audio/audio_output.h"
#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

std::vector<float> Wave() {
  std::vector<float> samples(512);
  for (size_t i = 0; i < samples.size(); ++i) {
    samples[i] = static_cast<float>(std::sin(0.05 * static_cast<double>(i)));
  }
  return samples;
}

TEST(AudioNoiseTest, MovesAMovingSignalByLessThanOneStep) {
  const std::vector<float> original = Wave();
  std::vector<float> noised = original;
  NoiseAudioSamples(42, 0, noised);
  int moved = 0;
  for (size_t i = 0; i < original.size(); ++i) {
    EXPECT_LE(std::fabs(noised[i] - original[i]), 2.6e-5f);
    moved += noised[i] != original[i] ? 1 : 0;
  }
  EXPECT_GT(moved, 400);
}

TEST(AudioNoiseTest, SameForTheSameKeyAndChannelOnly) {
  std::vector<float> a = Wave();
  std::vector<float> b = Wave();
  std::vector<float> other_channel = Wave();
  std::vector<float> other_key = Wave();
  NoiseAudioSamples(42, 0, a);
  NoiseAudioSamples(42, 0, b);
  NoiseAudioSamples(42, 1, other_channel);
  NoiseAudioSamples(43, 0, other_key);
  EXPECT_EQ(a, b);
  EXPECT_NE(a, other_channel);
  EXPECT_NE(a, other_key);
}

TEST(AudioNoiseTest, SilenceAndFlatRunsStayExact) {
  std::vector<float> samples = {0.0f, 0.0f, 0.5f, 0.5f, 0.5f, 0.0f};
  const std::vector<float> original = samples;
  NoiseAudioSamples(42, 0, samples);
  EXPECT_EQ(samples, original);
}

TEST(AudioNoiseTest, SpectrumMovesRelativelyAndKeepsSilence) {
  const float silent = -std::numeric_limits<float>::infinity();
  std::vector<float> decibels = {-80.25f, -91.5f, silent, -60.125f, -70.0f};
  const std::vector<float> original = decibels;
  NoiseAudioSpectrum(42, decibels);
  EXPECT_EQ(decibels[2], silent);
  for (size_t i : {0u, 1u, 3u, 4u}) {
    EXPECT_NE(decibels[i], original[i]);
    EXPECT_LE(std::fabs(decibels[i] - original[i]),
              std::fabs(original[i]) * 2.6e-5f);
  }
}

TEST(AudioNoiseTest, KeyComesFromTheSeed) {
  std::array<uint8_t, Seed::kSize> bytes = {};
  const uint64_t first = AudioNoiseKey(Seed(bytes));
  EXPECT_EQ(first, AudioNoiseKey(Seed(bytes)));
  bytes[5] = 9;
  EXPECT_NE(first, AudioNoiseKey(Seed(bytes)));
}

TEST(AudioOutputTest, BaseLatencyFollowsTheOsBuffer) {
  const AudioModel windows = {48000, 2, AudioBufferFrames(false)};
  EXPECT_DOUBLE_EQ(InteractiveBaseLatency(windows, 48000), 0.01);
  EXPECT_DOUBLE_EQ(InteractiveBaseLatency(windows, 44100), 0.01);
  const AudioModel macos = {48000, 2, AudioBufferFrames(true)};
  EXPECT_DOUBLE_EQ(InteractiveBaseLatency(macos, 48000), 256.0 / 48000);
  const AudioModel tiny = {48000, 2, 64};
  EXPECT_DOUBLE_EQ(InteractiveBaseLatency(tiny, 48000), 128.0 / 48000);
  EXPECT_EQ(InteractiveBaseLatency(windows, 0), 0);
}

}  // namespace
}  // namespace luzarix::core
