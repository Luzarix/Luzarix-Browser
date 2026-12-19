// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_AUDIO_AUDIO_OUTPUT_H_
#define LUZARIX_CORE_AUDIO_AUDIO_OUTPUT_H_

namespace luzarix::core {

// The default audio output of the device model (lbp/1 device.audio, row 11).
struct AudioModel {
  // AudioContext.sampleRate of a context without a page's own rate.
  int sample_rate = 48000;
  // destination.maxChannelCount (never above the real output's).
  int max_channel_count = 2;
  // The OS audio stack's fixed buffer in frames (256 on macOS); 0 for a
  // period of 10 ms (Windows' shared mode: 480 frames at 48 kHz).
  int buffer_frames = 0;
};

// The fixed buffer of the OS's audio stack (see AudioModel::buffer_frames).
int AudioBufferFrames(bool macos);

// AudioContext.baseLatency of the "interactive" (default) latency hint at
// |sample_rate|: the OS buffer or the 128-frame render quantum, whichever is
// longer, as Chrome computes it.
double InteractiveBaseLatency(const AudioModel& audio, double sample_rate);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_AUDIO_AUDIO_OUTPUT_H_
