"""The anchored edits of `screen/web-preferences.patch` (rows 23, 24): every page's web preferences carry the model's
input class (navigator.maxTouchPoints, pointer / hover media) and theme (prefers-*, forced-colors, inverted-colors)."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/screen/web-preferences.patch"

EDITS = {
    "content/browser/web_contents/web_contents_impl.cc": [
        include_after("content/browser/web_contents/web_contents_impl.h",
                      "luzarix/browser/hooks/web_preferences_source.h"),
        ("  web_preferences_ = std::make_unique<blink::web_pref::WebPreferences>(prefs);\n",
         "  web_preferences_ = std::make_unique<blink::web_pref::WebPreferences>(prefs);\n"
         "  // Luzarix: the device model's input class and theme (rows 23, 24) in\n"
         "  // place of the host's devices and settings.\n"
         "  luzarix::hooks::ApplyModelWebPreferences(GetBrowserContext(),\n"
         "                                           *web_preferences_);\n"),
    ],
}
