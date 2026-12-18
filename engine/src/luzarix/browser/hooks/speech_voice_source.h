// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_SPEECH_VOICE_SOURCE_H_
#define LUZARIX_BROWSER_HOOKS_SPEECH_VOICE_SOURCE_H_

#include "third_party/blink/public/mojom/speech/speech_synthesis.mojom-forward.h"

namespace content {
class BrowserContext;
}

// speechSynthesis of a browser context's device model (row 14): content's
// SpeechSynthesisImpl sends the model's voices in place of the host's and
// lets a model voice the host lacks speak with a host voice of its language.
// No dependency on content.
namespace luzarix::hooks {

struct SpeechVoiceSource {
  // Sends the model's voice list to |observer|; false without one.
  bool (*send_voices)(content::BrowserContext* context,
                      blink::mojom::SpeechSynthesisVoiceListObserver* observer);
  // Points |utterance| at a voice the host has.
  void (*to_host_voice)(content::BrowserContext* context,
                        blink::mojom::SpeechSynthesisUtterance& utterance);
};

// Installed once by the browser component at start.
void SetSpeechVoiceSource(SpeechVoiceSource source);

// False: Chrome sends the host's voices.
bool SendModelVoices(content::BrowserContext* context,
                     blink::mojom::SpeechSynthesisVoiceListObserver* observer);

void ToHostVoice(content::BrowserContext* context,
                 blink::mojom::SpeechSynthesisUtterance& utterance);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_SPEECH_VOICE_SOURCE_H_
