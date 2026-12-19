// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// The reading points follow Fury's audio patch (core/patches/
// 0040-audio-noise.patch, commit 53f7807), BSD-3-Clause; see NOTICE.

#include "luzarix/renderer/fingerprint/identity/audio_output.h"

#include <algorithm>

#include "luzarix/core/audio/audio_output.h"
#include "luzarix/renderer/fingerprint/process_model.h"

namespace luzarix::fingerprint {

std::optional<float> AudioSampleRate() {
  const core::DeviceModel* model = ModelFor("audio");
  if (!model || model->audio.sample_rate <= 0) {
    return std::nullopt;
  }
  return static_cast<float>(model->audio.sample_rate);
}

std::optional<double> AudioBaseLatency(double sample_rate) {
  const core::DeviceModel* model = ModelFor("audio");
  if (!model || !(sample_rate > 0)) {
    return std::nullopt;
  }
  return core::InteractiveBaseLatency(model->audio, sample_rate);
}

uint32_t AudioMaxChannelCount(uint32_t real) {
  const core::DeviceModel* model = ModelFor("audio");
  if (!model || model->audio.max_channel_count <= 0 || real == 0) {
    return real;
  }
  return std::min(real, static_cast<uint32_t>(model->audio.max_channel_count));
}

}  // namespace luzarix::fingerprint
