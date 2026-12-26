"""The anchored edits of `media/protected-video.patch` (row 17, WU-B2-25): PlayReady as Chrome offers it on the claimed
computer. Google compiles PlayReady into its own builds only; a browser that calls itself Google Chrome, has Widevine
and no PlayReady is told apart (docs/engines.md, PlayReady). The list of protection systems a frame gets
is completed from the device model, the media keys come from the component, and Windows' own PlayReady is never
registered: its process would reach the internet past the profile's route."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/media/protected-video.patch"

MEDIA = "content/browser/media/"
HOOK = "luzarix/browser/hooks/protected_video.h"

EDITS = {
    MEDIA + "key_system_support_impl.cc": [
        include_after(MEDIA + "key_system_support_impl.h", HOOK),
        ("  CHECK(IsValidKeySystemCapabilities(key_system_capabilities),\n",
         "  // Luzarix: PlayReady as the claimed computer has it (row 17).\n"
         "  if (allow_hw_secure_capability_check()) {\n"
         "    luzarix::hooks::OfferProtectedVideo(\n"
         "        render_frame_host().GetBrowserContext(), key_system_capabilities);\n"
         "  }\n"
         "  CHECK(IsValidKeySystemCapabilities(key_system_capabilities),\n"),
    ],
    MEDIA + "media_interface_proxy.cc": [
        include_after(MEDIA + "media_interface_proxy.h", HOOK),
        ("  // Handle `use_hw_secure_codecs` cases first.\n",
         "  // Luzarix: the keys behind the claimed computer's PlayReady (row 17).\n"
         "  if (luzarix::hooks::TakeProtectedVideoKeys(\n"
         "          render_frame_host().GetBrowserContext(), cdm_config.key_system,\n"
         "          render_frame_host().GetLastCommittedOrigin(), create_cdm_cb)) {\n"
         "    return;\n"
         "  }\n"
         "\n"
         "  // Handle `use_hw_secure_codecs` cases first.\n"),
    ],
    "content/browser/BUILD.gn": [
        ('    "//media/mojo/mojom",\n',
         '    "//luzarix/browser/hooks:protected_video",\n'
         '    "//media/mojo/mojom",\n'),
    ],
    "chrome/common/media/cdm_registration.cc": [
        ("void AddPlayReady(std::vector<content::CdmInfo>* cdms) {\n",
         "// Luzarix: not called, see RegisterCdmInfo().\n"
         "[[maybe_unused]] void AddPlayReady(std::vector<content::CdmInfo>* cdms) {\n"),
        ("#if BUILDFLAG(IS_WIN)\n"
         "#if BUILDFLAG(ENABLE_PLAYREADY)\n"
         "  AddPlayReady(cdms);\n"
         "#endif\n",
         "#if BUILDFLAG(IS_WIN)\n"
         "  // Luzarix: Windows' own PlayReady is never registered; a frame gets the\n"
         "  // claimed computer's answer (row 17).\n"),
    ],
}
