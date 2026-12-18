"""The anchored edits of `media/speech-voices.patch` (row 14): speechSynthesis.getVoices() lists the device model's
voice set, and speak() with a model voice the host lacks uses a host voice of its language. Both in the browser's
SpeechSynthesisImpl, which knows the frame's browser context."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/media/speech-voices.patch"

EDITS = {
    "content/browser/speech/speech_synthesis_impl.cc": [
        include_after("content/browser/speech/speech_synthesis_impl.h", "luzarix/browser/hooks/speech_voice_source.h"),
        ("      !TtsControllerImpl::GetInstance()->TtsPlatformLoading()) {\n"
         "    SendVoiceListToObserver(observer.get(), voices);\n"
         "  }\n",
         "      !TtsControllerImpl::GetInstance()->TtsPlatformLoading()) {\n"
         "    // Luzarix: the voices of the context's device model (row 14).\n"
         "    if (!luzarix::hooks::SendModelVoices(browser_context_, observer.get())) {\n"
         "      SendVoiceListToObserver(observer.get(), voices);\n"
         "    }\n"
         "  }\n"),
        ("  std::unique_ptr<TtsUtterance> tts_utterance =\n"
         "      std::make_unique<TtsUtteranceImpl>(browser_context_, web_contents_);\n",
         "  // Luzarix: a voice of the device model the host lacks speaks with a host\n"
         "  // voice of its language (row 14).\n"
         "  luzarix::hooks::ToHostVoice(browser_context_, *utterance);\n"
         "\n"
         "  std::unique_ptr<TtsUtterance> tts_utterance =\n"
         "      std::make_unique<TtsUtteranceImpl>(browser_context_, web_contents_);\n"),
        ("  for (auto& observer : observer_set_)\n"
         "    SendVoiceListToObserver(observer.get(), voices);\n",
         "  for (auto& observer : observer_set_) {\n"
         "    // Luzarix: the voices of the context's device model (row 14).\n"
         "    if (!luzarix::hooks::SendModelVoices(browser_context_, observer.get())) {\n"
         "      SendVoiceListToObserver(observer.get(), voices);\n"
         "    }\n"
         "  }\n"),
    ],
}
