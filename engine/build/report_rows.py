"""The rows of docs/reference/surfaces.md and how each one is covered: by probes of engine/tests/surfaces, by a named
check of engine_checks.py, or by nothing a page's script could read. A new row must be added here (a unit test says
so)."""

from __future__ import annotations

import re
from dataclasses import dataclass
from pathlib import Path

import common

REGISTER = common.ENGINE.parent / "docs" / "reference" / "surfaces.md"


@dataclass(frozen=True)
class Row:
    number: int
    name: str
    reports: str


@dataclass(frozen=True)
class Coverage:
    # Keys of a context's results (the probe folders); `geolocation` and `timing` come from pages of their own.
    probes: tuple[str, ...] = ()
    # Checks of engine_checks.py that cover the row outside the profile report.
    checks: tuple[str, ...] = ()
    # Why no script of a page can read the surface.
    unseen: str = ""
    # What covers the row where no check of the engine alone can.
    elsewhere: str = ""


def _probes(*names: str) -> Coverage:
    return Coverage(probes=names)


COVERAGE: dict[str, Coverage] = {
    **{name: _probes(name) for name in [
        "user_agent", "client_hints", "hardware", "screen", "timezone", "locale", "geolocation", "webgpu", "canvas",
        "audio", "fonts", "client_rects", "voices", "media_devices", "media_capabilities", "network_information",
        "storage_quota", "battery", "keyboard", "touch", "media_queries", "native_theme", "permissions", "plugins",
        "automation_signals", "timers", "wasm", "math", "gpu_behaviour", "chrome_defaults"]},
    "webgl": _probes("webgl", "webgl_readback"),
    "timing": _probes("scaling"),
    "eme": Coverage(checks=("widevine", "protected_video")),
    "webrtc": Coverage(checks=("webrtc", "leaks")),
    "clipboard": Coverage(checks=("clipboard",)),
    "chrome_surface": Coverage(checks=("chrome_surface",)),
    "built_in_ai": Coverage(checks=("built_in_ai",)),
    "chrome_words": Coverage(checks=("words", "background")),
    "owners_desktop": Coverage(checks=("unseen",)),
    "tls": Coverage(unseen="The TLS and HTTP/2 handshake is seen by the server only, not by a page's scripts; it is "
                           "compared with Chrome of the same version outside this report."),
    "default_extension": Coverage(elsewhere="Not part of this report, which opens the engine without the service: the "
                                            "service puts the extension into a profile before its first start. "
                                            "Covered by the service's test `default_extension` (lb-fake-engine)."),
    "trust_tokens": Coverage(elsewhere="Not part of this report, which opens the engine without the service: the "
                                       "service fetches the keys and lays them into the host folder. "
                                       "Covered by the service's test `trust_tokens` (lb-fake-engine)."),
    "site_security": Coverage(elsewhere="Not part of this report: it takes sites with every fault there is. Compared "
                                        "with Google Chrome by `drift_check.py` (`engine/tests/drift/sites.js`)."),
}

_LINE = re.compile(r"^\|\s*(\d+)\s*\|\s*`(\w+)`\s*\|\s*(.*?)\s*\|")


def rows(register: Path = REGISTER) -> list[Row]:
    """Every row of the register, in its order."""
    found = [_LINE.match(line) for line in register.read_text(encoding="utf-8").splitlines()]
    return [Row(int(m.group(1)), m.group(2), m.group(3)) for m in found if m]
