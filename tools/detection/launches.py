"""The control browser's switches: Chrome for Testing ships with its field-trial testing config, which no Google Chrome
runs with. The control run switches that config off and adds the features Google's public seed launches to every
Chrome of the version (`engine/build/chrome_launches.py` writes them to `launches.h`; the engine adds the same list to
its feature switches), so the control shows what a real Chrome of that version shows pages.
"""

from __future__ import annotations

import re
from pathlib import Path

DEFAULT_HEADER = Path(__file__).resolve().parents[2] / "engine" / "src" / "luzarix" / "core" / "chrome" / "launches.h"
FIELD_TRIAL_SWITCH = "--disable-field-trial-config"


def feature_names(header_text: str, array: str) -> list[str]:
    """The feature names listed in the C++ array called `array`."""
    found = re.search(rf"\b{array}\s*=\s*\{{(.*?)\}};", header_text, re.S)
    if not found:
        raise ValueError(f"not a launches.h: no {array} list")
    return re.findall(r'"([A-Za-z0-9_]+)"', re.sub(r"//[^\n]*", "", found.group(1)))


def launch_switches(header_text: str) -> list[str]:
    """`--enable-features=` and `--disable-features=` from the text of `launches.h` (`kLaunchedOn`, `kLaunchedOff`)."""
    on, off = feature_names(header_text, "kLaunchedOn"), feature_names(header_text, "kLaunchedOff")
    switches = []
    if on:
        switches.append(f"--enable-features={','.join(on)}")
    if off:
        switches.append(f"--disable-features={','.join(off)}")
    return switches


def control_switches(header_path: Path | None) -> list[str]:
    """The field-trial switch and the launches of `header_path` (the repository's `launches.h` by default)."""
    path = header_path or DEFAULT_HEADER
    return [FIELD_TRIAL_SWITCH, *launch_switches(path.read_text(encoding="utf-8"))]
