"""The anchored edits of `screen/screen-colors.patch` (row 24): the `color-gamut`, `dynamic-range`,
`video-dynamic-range` and `color` media features of the model's primary screen. Reading points of Clearcote 141
(BSD-3)."""

PATCH = "luzarix/20-fingerprint/screen/screen-colors.patch"

OWN_HEADER = '#include "third_party/blink/renderer/core/css/media_values.h"\n'

EDITS = {
    "third_party/blink/renderer/core/css/media_values.cc": [
        # The file includes its own header twice: anchor on the first one and the line after it.
        (OWN_HEADER + '\n#include "third_party/blink/public/common/css/scripting.h"\n',
         OWN_HEADER + '\n#include "luzarix/renderer/fingerprint/screen/screen_colors.h"  // Luzarix\n'
         '#include "third_party/blink/public/common/css/scripting.h"\n'),
        ("bool MediaValues::CalculateDeviceSupportsHDR(LocalFrame* frame) {\n"
         "  DCHECK(frame);\n"
         "  DCHECK(frame->GetPage());\n",
         "bool MediaValues::CalculateDeviceSupportsHDR(LocalFrame* frame) {\n"
         "  DCHECK(frame);\n"
         "  DCHECK(frame->GetPage());\n"
         "  // Luzarix: the dynamic range of the model's screen (row 24).\n"
         "  if (const std::optional<bool> hdr =\n"
         "          luzarix::fingerprint::ScreenHighDynamicRange()) {\n"
         "    return *hdr;\n"
         "  }\n"),
        ("int MediaValues::CalculateColorBitsPerComponent(LocalFrame* frame) {\n"
         "  DCHECK(frame);\n"
         "  DCHECK(frame->GetPage());\n",
         "int MediaValues::CalculateColorBitsPerComponent(LocalFrame* frame) {\n"
         "  DCHECK(frame);\n"
         "  DCHECK(frame->GetPage());\n"
         "  // Luzarix: the bits per component of the model's screen (row 24).\n"
         "  if (const std::optional<int> bits =\n"
         "          luzarix::fingerprint::ScreenBitsPerComponent()) {\n"
         "    return *bits;\n"
         "  }\n"),
        ("  return override_value.value_or(color_space_utilities::GetColorSpaceGamut(\n"
         "      frame->GetPage()->GetChromeClient().GetScreenInfo(*frame)));\n",
         "  if (override_value) {\n"
         "    return *override_value;\n"
         "  }\n"
         "  // Luzarix: the gamut of the model's screen (row 24); DevTools\n"
         "  // emulation still wins.\n"
         "  if (const auto gamut = luzarix::fingerprint::ScreenColorGamut()) {\n"
         "    using luzarix::core::ColorGamut;\n"
         "    return *gamut == ColorGamut::kRec2020 ? ColorSpaceGamut::BT2020\n"
         "           : *gamut == ColorGamut::kP3    ? ColorSpaceGamut::P3\n"
         "                                          : ColorSpaceGamut::SRGB;\n"
         "  }\n"
         "  return color_space_utilities::GetColorSpaceGamut(\n"
         "      frame->GetPage()->GetChromeClient().GetScreenInfo(*frame));\n"),
    ],
}
