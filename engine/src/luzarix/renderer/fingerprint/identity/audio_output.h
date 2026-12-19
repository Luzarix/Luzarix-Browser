// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_IDENTITY_AUDIO_OUTPUT_H_
#define LUZARIX_RENDERER_FINGERPRINT_IDENTITY_AUDIO_OUTPUT_H_

#include <cstdint>
#include <optional>

// The audio output of the device model (row 11). Without a model, or with
// audio left native, Chrome's own values stay.
namespace luzarix::fingerprint {

// The sample rate an AudioContext runs at when the page names none: the
// context really renders at it (Chrome resamples to the device).
std::optional<float> AudioSampleRate();

// AudioContext.baseLatency of the "interactive" hint at the context's
// |sample_rate|, from the OS's audio buffer.
std::optional<double> AudioBaseLatency(double sample_rate);

// destination.maxChannelCount of the real output |real|: the model's where
// it is lower, never more than the output has.
uint32_t AudioMaxChannelCount(uint32_t real);

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_IDENTITY_AUDIO_OUTPUT_H_
