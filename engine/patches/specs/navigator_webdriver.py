"""The anchored edits of `90-automation/navigator-webdriver.patch` (row 28): navigator.webdriver stays false in a
profile with a model, whatever switch or DevTools override would turn it on (the behaviour of fingerprint-chromium 009
and Fury 0300; written here)."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/90-automation/navigator-webdriver.patch"

EDITS = {
    "third_party/blink/renderer/core/frame/navigator.cc": [
        include_after("third_party/blink/renderer/core/frame/navigator.h",
                      "luzarix/renderer/fingerprint/automation/webdriver.h"),
        ("bool Navigator::webdriver() const {\n",
         "bool Navigator::webdriver() const {\n"
         "  // Luzarix: no automation trace (row 28).\n"
         "  if (luzarix::fingerprint::HidesAutomation()) {\n"
         "    return false;\n"
         "  }\n"),
    ],
}
