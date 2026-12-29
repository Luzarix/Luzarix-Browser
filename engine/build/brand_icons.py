"""The icons of Luzarix Browser in the engine: whole files put in the place of Chromium's own while `brand/` is there
(`ci/brand.py`); without it the engine keeps Chromium's. What each file is for, and why no site can see one, stands in
`engine/patches/luzarix/95-branding/README.md`: a file added here needs that answer first.
"""

from __future__ import annotations

import sys

from common import REPO

sys.path.insert(0, str(REPO / "ci"))
import brand  # noqa: E402  (after the folder of the repository's scripts is on the import path)

LOGO = "chrome/app/theme/chromium/product_logo"
SCALES = ("default_100_percent", "default_200_percent")
FILES = (
    "chrome/app/theme/chromium/win/chromium.ico",
    "chrome/app/theme/chromium/win/tiles/Logo.png",
    "chrome/app/theme/chromium/win/tiles/SmallLogo.png",
    f"{LOGO}.svg",
    f"{LOGO}_animation.svg",
    *(f"{LOGO}_{size}.png" for size in (16, 24, 48, 64, 128, 256)),
    *(f"chrome/app/theme/{scale}/chromium/product_logo_{name}.png" for scale in SCALES
      for name in ("16", "32", "name_22", "name_22_white")),
    *(f"components/resources/{scale}/chromium/product_logo{kind}.png" for scale in SCALES for kind in ("", "_white")),
    "components/vector_icons/chromium/product.icon",
    "components/vector_icons/chromium/product_refresh.icon",
    "components/omnibox/browser/vector_icons/chrome_product.icon",
    "components/omnibox/browser/vector_icons/product_chrome_refresh_old.icon",
    "components/omnibox/browser/vector_icons/product_old.icon",
    "ui/webui/resources/images/chrome_logo_dark.svg",
)


def brand_icons() -> dict[str, bytes]:
    """The content of every file the brand replaces."""
    folder = brand.icons("engine", FILES)
    return {rel: (folder / rel).read_bytes() for rel in FILES} if folder else {}
