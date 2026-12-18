// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/model_voices.h"

#include <string>
#include <utility>
#include <vector>

#include "content/public/browser/tts_controller.h"
#include "luzarix/browser/model/context_models.h"
#include "luzarix/core/speech/voices.h"
#include "url/gurl.h"

namespace luzarix::model {

namespace {

const std::vector<core::VoiceModel>* VoicesOf(
    content::BrowserContext* context) {
  const core::DeviceModel* model = ModelFor(context);
  if (!model || model->voices.empty() || !core::SurfaceOn(*model, "voices")) {
    return nullptr;
  }
  return &model->voices;
}

}  // namespace

bool SendModelVoices(content::BrowserContext* context,
                     blink::mojom::SpeechSynthesisVoiceListObserver* observer) {
  const std::vector<core::VoiceModel>* voices = VoicesOf(context);
  if (!voices) {
    return false;
  }
  std::vector<blink::mojom::SpeechSynthesisVoicePtr> list;
  for (const core::VoiceModel& voice : core::VoicesInChromeOrder(*voices)) {
    auto entry = blink::mojom::SpeechSynthesisVoice::New();
    entry->voice_uri = voice.name;
    entry->name = voice.name;
    entry->lang = voice.lang;
    entry->is_local_service = voice.local_service;
    entry->is_default = list.empty();
    list.push_back(std::move(entry));
  }
  observer->OnSetVoiceList(std::move(list));
  return true;
}

void ToHostVoice(content::BrowserContext* context,
                 blink::mojom::SpeechSynthesisUtterance& utterance) {
  const std::vector<core::VoiceModel>* voices = VoicesOf(context);
  if (!voices || utterance.voice.empty()) {
    return;
  }
  std::vector<content::VoiceData> host;
  content::TtsController::GetInstance()->GetVoices(context, GURL(), &host);
  std::vector<std::string> host_names;
  for (const content::VoiceData& voice : host) {
    host_names.push_back(voice.name);
  }
  const core::SpeakRequest chosen = core::HostVoiceFor(
      *voices, host_names, {utterance.voice, utterance.lang});
  utterance.voice = chosen.voice;
  utterance.lang = chosen.lang;
}

}  // namespace luzarix::model
