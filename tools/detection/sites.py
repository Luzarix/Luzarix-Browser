"""The detection sites one run visits: a name (also the file stem of the saved page text), the address and how many
seconds the page is given after it loaded (the sites run their own tests and render the verdict late).

Only sites that are fine with one ordinary visit belong here. A service that must not be driven by a script is tested
by hand in a visible window instead.
"""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class Site:
    name: str
    url: str
    settle_seconds: int


SITES: tuple[Site, ...] = (
    Site("creepjs", "https://abrahamjuliot.github.io/creepjs/", 45),
    Site("browserleaks-js", "https://browserleaks.com/javascript", 20),
    Site("browserleaks-canvas", "https://browserleaks.com/canvas", 20),
    Site("browserleaks-webgl", "https://browserleaks.com/webgl", 25),
    Site("browserleaks-webrtc", "https://browserleaks.com/webrtc", 25),
    Site("browserleaks-fonts", "https://browserleaks.com/fonts", 30),
    Site("pixelscan", "https://pixelscan.net/fingerprint-check", 45),
    Site("browserscan", "https://www.browserscan.net/", 45),
    Site("fingerprint", "https://fingerprint.com/demo/", 30),
)


def names() -> list[str]:
    return [site.name for site in SITES]


def select(wanted: list[str] | None) -> list[Site]:
    """The sites called `wanted` in the order of the list; every site when `wanted` is empty. Unknown names raise."""
    if not wanted:
        return list(SITES)
    unknown = sorted(set(wanted) - set(names()))
    if unknown:
        raise ValueError(f"unknown site: {', '.join(unknown)} (known: {', '.join(names())})")
    return [site for site in SITES if site.name in wanted]


def parse_list(text: str | None) -> list[str]:
    """A comma separated option value → names (blank entries dropped)."""
    return [part.strip() for part in (text or "").split(",") if part.strip()]
