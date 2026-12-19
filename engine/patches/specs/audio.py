"""The anchored edits of `noise/audio.patch` (row 11): an AudioContext without a page's own sample rate runs at the
model's, baseLatency of the interactive hint follows the model's OS buffer, destination.maxChannelCount is the model's
(never above the output's), and OfflineAudioContext results and AnalyserNode float data carry the profile's audio
noise. Reading points of Fury 0040 (BSD-3-Clause)."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/noise/audio.patch"

WEBAUDIO = "third_party/blink/renderer/modules/webaudio/"
OUTPUT = "luzarix/renderer/fingerprint/identity/audio_output.h"
NOISE = "luzarix/renderer/fingerprint/noise/audio_readback.h"
VALIDATE = "  // Validate options before trying to construct the actual context.\n"
LATENCY = ("  base_latency_ = context_sample_rate > 0.0\n"
           "                      ? base_latency_frames / context_sample_rate\n"
           "                      : 0.0;\n")
RESOLVE = "  resolver->Resolve(rendered_buffer.Get());\n"
CHANNELS = "  return platform_destination_ ? platform_destination_->MaxChannelCount() : 0;\n"


def analysed(call: str, noise: str) -> tuple[str, str]:
    """An AnalyserNode getter followed by the noise of what it wrote."""
    return call, (call + "  // Luzarix: the profile's audio noise (row 11).\n"
                  f"  luzarix::fingerprint::{noise}(array->AsSpan());\n")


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
    WEBAUDIO + "offline_audio_context.cc": [
        include_after(WEBAUDIO + "offline_audio_context.h", NOISE),
        (RESOLVE,
         "  // Luzarix: the profile's audio noise on the rendered samples (row 11).\n"
         "  for (unsigned channel = 0; channel < rendered_buffer->numberOfChannels();\n"
         "       ++channel) {\n"
         "    luzarix::fingerprint::NoiseRenderedChannel(\n"
         "        channel, rendered_buffer->getChannelData(channel)->AsSpan());\n"
         "  }\n" + RESOLVE),
    ],
    WEBAUDIO + "analyser_node.cc": [
        include_after(WEBAUDIO + "analyser_node.h", NOISE),
        analysed("  GetAnalyserHandler().GetFloatFrequencyData(array.Get(),\n"
                 "                                             context()->currentTime());\n",
                 "NoiseAnalyserFrequencies"),
        analysed("  GetAnalyserHandler().GetFloatTimeDomainData(array.Get());\n", "NoiseAnalyserSamples"),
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
