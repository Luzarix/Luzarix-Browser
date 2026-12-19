// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_NOISE_AUDIO_READBACK_H_
#define LUZARIX_RENDERER_FINGERPRINT_NOISE_AUDIO_READBACK_H_

#include <cstdint>

#include "base/containers/span.h"

// The profile's audio noise (row 11, core/noise/audio_noise.h) where a page
// reads computed audio: OfflineAudioContext results and AnalyserNode data.
// The graph itself renders untouched, so what a page plays is unchanged.
// Nothing happens without a model or with the audio noise off.
namespace luzarix::fingerprint {

// One channel of a rendered OfflineAudioContext buffer, before the page gets
// it (the promise and the complete event hand over the same buffer).
void NoiseRenderedChannel(uint32_t channel, base::span<float> samples);

// AnalyserNode.getFloatFrequencyData() (decibels) and
// getFloatTimeDomainData() (samples). The byte variants are left alone: the
// noise is far below one of their steps.
void NoiseAnalyserFrequencies(base::span<float> decibels);
void NoiseAnalyserSamples(base::span<float> samples);

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_NOISE_AUDIO_READBACK_H_
