"""The anchored edits of `locale/last-modified.patch` (row 5): `document.lastModified` in the page's time zone. Blink
explodes the time in the system's zone there, while `Date` and `Intl` go by ICU's: a page comparing the two saw the
computer's own zone behind the model's."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/locale/last-modified.patch"

DOM = "third_party/blink/renderer/core/dom/"
SYSTEM_CLOCK = ("  base::Time time = lastModifiedTime().value_or(base::Time::Now());\n"
                "  base::Time::Exploded exploded;\n"
                "  time.LocalExplode(&exploded);\n")

EDITS = {
    DOM + "document.cc": [
        include_after(DOM + "document.h", "luzarix/renderer/fingerprint/locale/timezone.h"),
        (SYSTEM_CLOCK,
         "  base::Time time = lastModifiedTime().value_or(base::Time::Now());\n"
         "  // Luzarix: the zone `Date` goes by, not the system's (row 5).\n"
         "  const base::Time::Exploded exploded =\n"
         "      luzarix::fingerprint::OnPageClock(time);\n"),
    ],
}
