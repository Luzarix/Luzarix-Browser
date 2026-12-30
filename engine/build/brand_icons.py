"""The icons of Luzarix Browser in the engine: whole files put in the place of Chromium's own while `brand/` is there
(`ci/brand.py`); without it the engine keeps Chromium's. What each file is for, and why no site can see one, stands in
`engine/patches/luzarix/95-branding/README.md`: a file added here needs that answer first.
"""

from __future__ import annotations

import hashlib
import struct
import sys
from pathlib import Path

from common import REPO, read_json, write_json

sys.path.insert(0, str(REPO / "ci"))
import brand  # noqa: E402  (after the folder of the repository's scripts is on the import path)

PROGRAM_ICON = "chrome/app/theme/chromium/win/chromium.ico"
# The programs that carry it, and the resource scripts that put it there.
CARRIED_BY = {"chrome.exe": "chrome/app/chrome_exe.rc", "chrome.dll": "chrome/app/chrome_dll.rc"}
STATE_FILE = "program-icon.json"
LOGO = "chrome/app/theme/chromium/product_logo"
SCALES = ("default_100_percent", "default_200_percent")
FILES = (
    PROGRAM_ICON,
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


def renew_programs(tree: Path, state_dir: Path, icons: dict[str, bytes]) -> bool:
    """Makes ninja compile the resource scripts again when the programs' icon is another one than at the last build: the
    resource compiler of ungoogled-chromium tells ninja nothing of the files a script names, so a build that goes on
    from an earlier one would keep the old icon."""
    now = hashlib.sha256(icons[PROGRAM_ICON]).hexdigest() if PROGRAM_ICON in icons else None
    if read_json(state_dir / STATE_FILE, {"icon": None})["icon"] == now:
        return False
    for script in CARRIED_BY.values():
        (tree / script).touch()
    write_json(state_dir / STATE_FILE, {"icon": now})
    return True


def pictures(ico: bytes) -> list[bytes]:
    """The pictures of an `.ico` file, each as a program carries it."""
    count = struct.unpack_from("<H", ico, 4)[0]
    places = (struct.unpack_from("<II", ico, 6 + 16 * index + 8) for index in range(count))
    return [ico[start:start + size] for size, start in places]


def check_programs(out_dir: Path, icons: dict[str, bytes]) -> None:
    """Stops the packaging when a program of the build does not carry the icon of the brand."""
    if PROGRAM_ICON not in icons:
        return
    wanted = pictures(icons[PROGRAM_ICON])
    for program in CARRIED_BY:
        content = (out_dir / program).read_bytes()
        if not all(picture in content for picture in wanted):
            raise SystemExit(f"{program} does not carry the icon of brand/: its resource script was not compiled again")
