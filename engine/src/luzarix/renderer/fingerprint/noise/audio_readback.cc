// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// The readback point of rendered buffers follows Fury's audio noise
// (core/patches/0040-audio-noise.patch, commit 53f7807), BSD-3-Clause; see
// NOTICE.

#include "luzarix/renderer/fingerprint/noise/audio_readback.h"

#include <optional>
#include <span>

#include "luzarix/core/noise/audio_noise.h"
#include "luzarix/core/noise/seed.h"
#include "luzarix/renderer/fingerprint/process_model.h"

namespace luzarix::fingerprint {

namespace {

// The channel of analyser time-domain data: apart from rendered channels.
constexpr uint32_t kAnalyserChannel = 0xfffffffeu;

std::optional<uint64_t> AudioKey() {
  const core::DeviceModel* model = ModelFor("audio");
  if (!model || !model->noise.audio) {
    return std::nullopt;
  }
  return core::AudioNoiseKey(core::Seed(model->noise.seed));
}

}  // namespace

void NoiseRenderedChannel(uint32_t channel, base::span<float> samples) {
  if (const std::optional<uint64_t> key = AudioKey()) {
    core::NoiseAudioSamples(*key, channel, std::span<float>(samples));
  }
}

void NoiseAnalyserFrequencies(base::span<float> decibels) {
  if (const std::optional<uint64_t> key = AudioKey()) {
    core::NoiseAudioSpectrum(*key, std::span<float>(decibels));
  }
}

void NoiseAnalyserSamples(base::span<float> samples) {
  if (const std::optional<uint64_t> key = AudioKey()) {
    core::NoiseAudioSamples(*key, kAnalyserChannel,
                            std::span<float>(samples));
  }
}

}  // namespace luzarix::fingerprint
