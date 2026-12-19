// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/audio/audio_output.h"

#include <algorithm>
#include <cmath>

namespace luzarix::core {

namespace {

// Chrome's render quantum.
constexpr double kRenderQuantumFrames = 128;

}  // namespace

int AudioBufferFrames(bool macos) {
  // CoreAudio's buffer of Chrome on macOS; Windows' shared-mode period is
  // 10 ms whatever the rate (Fury's measurements, core/patches/
  // 0040-audio-noise.patch, commit 53f7807).
  return macos ? 256 : 0;
}

double InteractiveBaseLatency(const AudioModel& audio, double sample_rate) {
  if (!(sample_rate > 0)) {
    return 0;
  }
  const double frames = audio.buffer_frames > 0
                            ? audio.buffer_frames
                            : std::round(sample_rate / 100);
  return std::max(frames, kRenderQuantumFrames) / sample_rate;
}

}  // namespace luzarix::core
