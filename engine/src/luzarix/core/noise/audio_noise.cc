// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//
// Ported from Fury's audio noise (core/patches/0040-audio-noise.patch,
// commit 53f7807), Copyright 2026 The Fury Authors, BSD-3-Clause; see NOTICE.

#include "luzarix/core/noise/audio_noise.h"

#include <cmath>
#include <cstddef>

namespace luzarix::core {

namespace {

// The channel number of analyser spectra: apart from every real channel.
constexpr uint32_t kSpectrumChannel = 0xffffffffu;

uint64_t SampleHash(uint64_t key, uint32_t channel, size_t index) {
  uint64_t h = key;
  h = (h ^ (channel * 0x9e3779b9ull)) * 0x100000001b3ull;
  h = (h ^ index) * 0x100000001b3ull;
  return h ^ (h >> 29);
}

// The signed step of sample |index|: sign from the hash, size from its next
// eight bits, in units of 1e-7.
float Step(uint64_t key, uint32_t channel, size_t index) {
  const uint64_t h = SampleHash(key, channel, index);
  const float size = static_cast<float>((h >> 1) & 0xff) * 1.0e-7f;
  return (h & 1) ? size : -size;
}

// Applies |move| to every sample that is not silent, flat or not finite.
template <typename Move>
void NoiseMoving(std::span<float> values, Move move) {
  // The original value of the previous sample: values[i - 1] has moved by
  // the time i is reached.
  float previous = 0.0f;
  for (size_t i = 0; i < values.size(); ++i) {
    const float original = values[i];
    const bool flat = original == 0.0f || !std::isfinite(original) ||
                      (i > 0 && original == previous) ||
                      (i + 1 < values.size() && original == values[i + 1]);
    previous = original;
    if (!flat) {
      values[i] = move(original, i);
    }
  }
}

}  // namespace

uint64_t AudioNoiseKey(const Seed& seed) {
  NoiseStream stream(seed, "audio", "samples");
  return stream.Next();
}

void NoiseAudioSamples(uint64_t key,
                       uint32_t channel,
                       std::span<float> samples) {
  NoiseMoving(samples, [&](float value, size_t i) {
    return value + Step(key, channel, i);
  });
}

void NoiseAudioSpectrum(uint64_t key, std::span<float> decibels) {
  NoiseMoving(decibels, [&](float value, size_t i) {
    const float step = Step(key, kSpectrumChannel, i);
    return value + value * (step + (step < 0 ? -1.0e-7f : 1.0e-7f));
  });
}

}  // namespace luzarix::core
