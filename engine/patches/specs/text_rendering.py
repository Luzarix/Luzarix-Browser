"""The anchored edits of `fonts/text-rendering.patch` (ADR 0010): right after Chrome reads the system's font settings
into a page's or a worker's renderer preferences, the device model's text settings (font smoothing, subpixel order,
the ClearType tuner's contrast and gamma) replace them, so the profile's renderers draw text as the model's PC does."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/fonts/text-rendering.patch"

EDITS = {
    "chrome/browser/renderer_preferences_util.cc": [
        include_after("chrome/browser/renderer_preferences_util.h",
                      "luzarix/browser/hooks/renderer_preferences_source.h"),
        ("  content::UpdateFontRendererPreferencesFromSystemSettings(prefs);\n#endif\n",
         "  content::UpdateFontRendererPreferencesFromSystemSettings(prefs);\n#endif\n"
         "  // Luzarix: the device model's text settings in place of the host's\n"
         "  // (ADR 0010).\n"
         "  luzarix::hooks::ApplyModelRendererPreferences(profile, *prefs);\n"),
    ],
}
