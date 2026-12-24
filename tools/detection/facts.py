"""What each site says about the browser, as named facts read from the page text.

A fact is a regular expression over the whitespace-collapsed page text (`pagetext.blob`): the first group of the first
match is its value, or the unique matches of the group joined with ", " when `many` is set. `scope`, when given, is
another expression whose first group is the part of the text the fact is searched in. A fact that finds nothing has
the value `None`; the report shows it as "not found", which is not a difference when both sources miss it.
"""

from __future__ import annotations

import re
from dataclasses import dataclass


@dataclass(frozen=True)
class Fact:
    label: str
    pattern: str
    many: bool = False
    scope: str | None = None


MAX_VALUE = 160


def shorten(value: str) -> str:
    return value if len(value) <= MAX_VALUE else value[:MAX_VALUE - 1] + "…"


def fact_value(fact: Fact, text: str) -> str | None:
    if fact.scope:
        found = re.search(fact.scope, text)
        if not found:
            return None
        text = found.group(1)
    if fact.many:
        values = list(dict.fromkeys(m.strip() for m in re.findall(fact.pattern, text)))
        return shorten(", ".join(values)) if values else None
    found = re.search(fact.pattern, text)
    return shorten(found.group(1).strip()) if found else None


ANGLE = r"(ANGLE \((?:[^()]|\([^()]*\))*\))"  # "ANGLE (vendor, renderer (0x1234) Direct3D11 vs_5_0 ps_5_0, D3D11)"


def json_flag(key: str) -> str:
    """A boolean member of a JSON object shown on a page, tolerant of the spaces a collapsed text puts around it."""
    return rf'"{key}"\s*:\s*(true|false)'


FACTS: dict[str, tuple[Fact, ...]] = {
    "creepjs": (
        Fact("like headless", r"(\d+)% like headless"),
        Fact("headless", r"(\d+)% headless"),
        Fact("stealth", r"(\d+)% stealth"),
        Fact("WebRTC candidates", r"typ (host|srflx|relay|prflx)", many=True),
        Fact("timezone", r"Timezone ?[0-9a-f]{8} (.+?) -?\d{6,}"),
        Fact("GPU", ANGLE),
        Fact("cores / RAM", r"cores: (\d+, ram: \d+)"),
        Fact("screen", r"\.\.\.screen: (\d+ x \d+)"),
        Fact("resistance", r"Resistance ?[0-9a-f]{8} (privacy: \w+ security: \w+ mode: \w+ extension: \w+)"),
    ),
    "pixelscan": (
        Fact("verdict", r"Your Browser Fingerprint is (\w+)"),
        Fact("masking", r"((?:No )?[Mm]asking detected)"),
        Fact("automation", r"((?:No )?[Aa]utomated behavior detected)"),
        Fact("proxy", r"((?:No )?[Pp]roxy detected)"),
        Fact("timezone", r"(Timezone \w+)"),
        Fact("font hash", r"Font hash ([0-9a-f]{32})"),
    ),
    "browserscan": (
        Fact("authenticity", r"fingerprint authenticity: (\d+%)"),
        Fact("deductions", r"([A-Za-z][A-Za-z ]+? -\d+%)", many=True,
             scope=r"fingerprint authenticity: \d+% (?:Unexpand )?(?:Ad )*(.*?) What websites see about you"),
        Fact("bot", r"Bot Detection: ?(Yes|No)"),
        Fact("proxy", r"Proxy: ?(Yes|No)"),
        Fact("browser", r"Browser: (Chrome [\d.]+)"),
        Fact("canvas", r"\bCanvas ([0-9A-F]{8})\b"),
        Fact("WebGL", r"\bWebGL ([0-9A-F]{8})\b"),
        Fact("audio", r"\bAudio ([0-9A-F]{8})\b"),
        Fact("client rects", r"Client Rects ([0-9A-F]{8})"),
        Fact("unmasked renderer", r"Unmasked Renderer " + ANGLE),
    ),
    "fingerprint": (
        Fact("browser", r'"browser_name"\s*:\s*"([^"]+)"'),
        Fact("suspect score", r'"suspect_score"\s*:\s*(\d+)'),
        Fact("bot", r'"bot"\s*:\s*"(\w+)"'),
        Fact("tampering", json_flag("tampering")),
        Fact("anti-detect browser", json_flag("anti_detect_browser")),
        Fact("incognito", json_flag("incognito")),
        Fact("VPN", json_flag("vpn")),
        Fact("VPN origin timezone", r'"vpn_origin_timezone"\s*:\s*"([^"]+)"'),
    ),
    "browserleaks-js": (
        Fact("webdriver", r"\bwebdriver (true|false)"),
        Fact("globalPrivacyControl", r"\bglobalPrivacyControl (true|false)"),
        Fact("pdfViewerEnabled", r"\bpdfViewerEnabled (true|false)"),
        Fact("hardwareConcurrency", r"\bhardwareConcurrency (\d+)"),
        Fact("deviceMemory", r"\bdeviceMemory (\d+)"),
        Fact("languages", r"\blanguages (\[[^\]]*\])"),
        Fact("timeZone", r"\btimeZone ([A-Za-z_]+/[A-Za-z_]+)"),
        Fact("platform", r"\bplatform (Win32|MacIntel|Linux[\w ]*)"),
    ),
    "browserleaks-canvas": (
        Fact("signature", r"Signature ([0-9A-F]{32})"),
        Fact("number of colors", r"Number of Colors (\d+)"),
    ),
    "browserleaks-webgl": (
        Fact("report hash", r"WebGL Report Hash ([0-9A-F]{32})"),
        Fact("image hash", r"WebGL Image Hash ([0-9A-F]{32})"),
        Fact("unmasked vendor", r"Unmasked Vendor [^A-Za-z]*(.+?) Unmasked Renderer"),
        Fact("unmasked renderer", r"Unmasked Renderer [^A-Za-z]*" + ANGLE),
    ),
    "browserleaks-webrtc": (
        Fact("leak test", r"WebRTC Leak Test [^A-Za-z]*((?:No )?Leak)"),
        Fact("local address", r"Local IP Address ([^ ]+)"),
        Fact("remote address", r"IPv4 Address ([\d.]+)"),
    ),
    "browserleaks-fonts": (
        Fact("font metrics hash", r"Font Metrics:? Fingerprint [^0-9A-F]*([0-9A-F]{32})"),
        Fact("fonts and metrics", r"Report (\d+ fonts and \d+ unique metrics found)"),
        Fact("unicode glyphs hash", r"Unicode Glyphs:? Fingerprint [^0-9A-F]*([0-9A-F]{8})"),
    ),
}


def extract(site: str, text: str) -> dict[str, str | None]:
    """Every fact of `site` read from the collapsed page `text` (label → value or None), in the order of the list."""
    return {fact.label: fact_value(fact, text) for fact in FACTS.get(site, ())}
