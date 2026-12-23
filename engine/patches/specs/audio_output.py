"""The anchored edits of `identity/audio-output.patch` (row 11): an AudioContext without a page's own sample rate runs
at the model's, baseLatency of the interactive hint follows the model's OS buffer, and destination.maxChannelCount is
the model's (never above the output's). Rendered audio is never changed (ADR 0010). Reading points of Fury 0040
(BSD-3-Clause)."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/identity/audio-output.patch"

WEBAUDIO = "third_party/blink/renderer/modules/webaudio/"
OUTPUT = "luzarix/renderer/fingerprint/identity/audio_output.h"
VALIDATE = "  // Validate options before trying to construct the actual context.\n"
LATENCY = ("  base_latency_ = context_sample_rate > 0.0\n"
           "                      ? base_latency_frames / context_sample_rate\n"
           "                      : 0.0;\n")
CHANNELS = "  return platform_destination_ ? platform_destination_->MaxChannelCount() : 0;\n"

EDITS = {
    WEBAUDIO + "audio_context.cc": [
        include_after(WEBAUDIO + "audio_context.h", OUTPUT),
        (VALIDATE,
         "  // Luzarix: without a sample rate of the page's own, the context runs at\n"
         "  // the device model's (row 11).\n"
         "  if (!sample_rate.has_value()) {\n"
         "    sample_rate = luzarix::fingerprint::AudioSampleRate();\n"
         "  }\n\n" + VALIDATE),
        (LATENCY,
         LATENCY +
         "  // Luzarix: the interactive latency of the device model's OS (row 11).\n"
         "  if (latency_hint.Category() == WebAudioLatencyHint::kCategoryInteractive) {\n"
         "    base_latency_ = luzarix::fingerprint::AudioBaseLatency(context_sample_rate)\n"
         "                        .value_or(base_latency_);\n"
         "  }\n"),
    ],
    WEBAUDIO + "realtime_audio_destination_handler.cc": [
        include_after(WEBAUDIO + "realtime_audio_destination_handler.h", OUTPUT),
        (CHANNELS,
         "  // Luzarix: the channels of the device model's output, never more than\n"
         "  // the output has (row 11).\n"
         "  return platform_destination_\n"
         "             ? luzarix::fingerprint::AudioMaxChannelCount(\n"
         "                   platform_destination_->MaxChannelCount())\n"
         "             : 0;\n"),
    ],
    WEBAUDIO + "BUILD.gn": [
        ('    "//services/metrics/public/cpp:ukm_builders",\n    "//third_party/blink/renderer/modules/mediastream",\n',
         '    "//luzarix/renderer/fingerprint",\n    "//services/metrics/public/cpp:ukm_builders",\n'
         '    "//third_party/blink/renderer/modules/mediastream",\n'),
    ],
}
