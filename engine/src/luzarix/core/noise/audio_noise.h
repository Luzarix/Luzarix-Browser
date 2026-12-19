// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//
// The sample noise is ported from Fury's audio noise (core/patches/
// 0040-audio-noise.patch, commit 53f7807), Copyright 2026 The Fury Authors,
// BSD-3-Clause; see NOTICE.

#ifndef LUZARIX_CORE_NOISE_AUDIO_NOISE_H_
#define LUZARIX_CORE_NOISE_AUDIO_NOISE_H_

#include <cstdint>
#include <span>

#include "luzarix/core/noise/seed.h"

namespace luzarix::core {

// Audio noise (row 11) that a page cannot hear and cannot average away: each
// sample moves by at most 2.55e-5 (about one step of 16-bit audio), decided
// by (key, channel, index), so rendering the same graph twice gives the same
// numbers. Silence and flat runs (a sample equal to a neighbour) stay exact:
// an unconnected graph renders exact zeros on every machine, and so does a
// constant source. What differs between machines is the shape of a moving
// signal, and every sample of that moves.

// The key of a profile's audio noise: the same on every computer.
uint64_t AudioNoiseKey(const Seed& seed);

// Rendered samples of one channel (OfflineAudioContext results,
// AnalyserNode time-domain data), noised in place.
void NoiseAudioSamples(uint64_t key, uint32_t channel, std::span<float> samples);

// AnalyserNode frequency data in decibels, noised in place by the same rules
// relative to each value (at most 2.56e-5 of it); -Infinity (silence) stays.
void NoiseAudioSpectrum(uint64_t key, std::span<float> decibels);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_NOISE_AUDIO_NOISE_H_
