// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_MODEL_VOICES_H_
#define LUZARIX_BROWSER_MODEL_MODEL_VOICES_H_

#include "third_party/blink/public/mojom/speech/speech_synthesis.mojom.h"

namespace content {
class BrowserContext;
}

namespace luzarix::model {

// speechSynthesis.getVoices() of |context| is its model's voice set (row 14),
// as Chrome sends a list: voiceURI = name, the first voice the default.
// False when the model names no voices or leaves `voices` native.
bool SendModelVoices(content::BrowserContext* context,
                     blink::mojom::SpeechSynthesisVoiceListObserver* observer);

// speak() with a model voice the host lacks asks the host's speech engine for
// a voice of that voice's language: Chrome would refuse the unknown name,
// while on the model's device the voice speaks.
void ToHostVoice(content::BrowserContext* context,
                 blink::mojom::SpeechSynthesisUtterance& utterance);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_MODEL_VOICES_H_
