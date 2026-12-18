// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/speech_voice_source.h"

#include <atomic>

namespace luzarix::hooks {

namespace {

using SendVoices = decltype(SpeechVoiceSource::send_voices);
using ToHost = decltype(SpeechVoiceSource::to_host_voice);

constinit std::atomic<SendVoices> g_send_voices{nullptr};
constinit std::atomic<ToHost> g_to_host_voice{nullptr};

}  // namespace

void SetSpeechVoiceSource(SpeechVoiceSource source) {
  g_send_voices.store(source.send_voices, std::memory_order_release);
  g_to_host_voice.store(source.to_host_voice, std::memory_order_release);
}

bool SendModelVoices(content::BrowserContext* context,
                     blink::mojom::SpeechSynthesisVoiceListObserver* observer) {
  const SendVoices send = g_send_voices.load(std::memory_order_acquire);
  return send && send(context, observer);
}

void ToHostVoice(content::BrowserContext* context,
                 blink::mojom::SpeechSynthesisUtterance& utterance) {
  if (const ToHost to_host = g_to_host_voice.load(std::memory_order_acquire)) {
    to_host(context, utterance);
  }
}

}  // namespace luzarix::hooks
