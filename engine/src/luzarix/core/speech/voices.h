// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_SPEECH_VOICES_H_
#define LUZARIX_CORE_SPEECH_VOICES_H_

#include <string>
#include <vector>

namespace luzarix::core {

// A voice of speechSynthesis.getVoices() (row 14): an entry of the model's
// voice set (the catalogue document of device.voices).
struct VoiceModel {
  std::string name;
  std::string lang;
  bool local_service = true;
  bool is_default = false;
};

// The voices in the order Chrome sends them, whose first voice is the
// default: the model's order with its default voice moved first.
std::vector<VoiceModel> VoicesInChromeOrder(
    const std::vector<VoiceModel>& voices);

// The voice and language speak() asks the host's speech engine for.
struct SpeakRequest {
  std::string voice;
  std::string lang;
};

// speak() with |requested| (a voice name, maybe empty, and the utterance's
// language) on a host whose voices are |host_voices|: a voice of the model
// the host lacks speaks with a host voice of its language (Chrome refuses a
// voice name it does not know), anything else goes to the host unchanged.
SpeakRequest HostVoiceFor(const std::vector<VoiceModel>& model,
                          const std::vector<std::string>& host_voices,
                          const SpeakRequest& requested);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_SPEECH_VOICES_H_
