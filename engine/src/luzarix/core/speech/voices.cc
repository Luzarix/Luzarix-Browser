// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/speech/voices.h"

#include <algorithm>
#include <string>
#include <vector>

namespace luzarix::core {

std::vector<VoiceModel> VoicesInChromeOrder(
    const std::vector<VoiceModel>& voices) {
  std::vector<VoiceModel> ordered = voices;
  const auto first_default =
      std::find_if(ordered.begin(), ordered.end(),
                   [](const VoiceModel& voice) { return voice.is_default; });
  if (first_default != ordered.end()) {
    std::rotate(ordered.begin(), first_default, first_default + 1);
  }
  return ordered;
}

SpeakRequest HostVoiceFor(const std::vector<VoiceModel>& model,
                          const std::vector<std::string>& host_voices,
                          const SpeakRequest& requested) {
  if (requested.voice.empty() ||
      std::find(host_voices.begin(), host_voices.end(), requested.voice) !=
          host_voices.end()) {
    return requested;
  }
  const auto voice = std::find_if(
      model.begin(), model.end(),
      [&](const VoiceModel& entry) { return entry.name == requested.voice; });
  if (voice == model.end()) {
    return requested;
  }
  return SpeakRequest{std::string(),
                      requested.lang.empty() ? voice->lang : requested.lang};
}

}  // namespace luzarix::core
