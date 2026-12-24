"""The keyboard of a language alone, as the service picks it for a profile that never pinned one
(service/crates/logic/lb-locale: `keyboard_of_language` and `interface_locale`). The tables are read from the
service's sources, so they exist once."""

from __future__ import annotations

import re
from pathlib import Path

import common

LOCALE = common.ENGINE.parent / "service" / "crates" / "logic" / "lb-locale" / "src"
# The interface locale of a language Chrome has no pack of.
DEFAULT = "en-US"


def _table(path: Path, name: str) -> str:
    """The text of the `const` array `name`."""
    source = path.read_text(encoding="utf-8")
    start = source.index(f"const {name}:")
    return source[start:source.index("\n];", start)]


def computers() -> list[tuple[str, str]]:
    """(display language, keyboard) of each row of COMPUTERS, in order."""
    return re.findall(r'\(\s*"([A-Za-z0-9-]+)",\s*"([A-Za-z0-9-]+)",\s*&\[', _table(LOCALE / "countries.rs",
                                                                                "COMPUTERS"))


def shipped() -> list[str]:
    """The locales Chrome has an interface in."""
    return re.findall(r'\(\s*"([A-Za-z0-9-]+)",\s*"', _table(LOCALE / "chrome.rs", "ACCEPT_LANGUAGES"))


def interface_locale(language: str) -> str:
    packs = {locale.lower(): locale for locale in shipped()}
    lower = language.lower()
    if lower in packs:
        return packs[lower]
    base = lower.split("-")[0]
    if base == "en" and lower != "en":
        return "en-GB"
    if base == "es" and lower != "es-es":
        return "es-419"
    if base == "pt":
        return "pt-BR" if lower == "pt" else "pt-PT"
    if base == "zh":
        return "zh-TW" if any(part in lower for part in ("hant", "hk", "mo")) else "zh-CN"
    renamed = {"no": "nb", "nn": "nb", "iw": "he", "tl": "fil"}
    return renamed.get(base) or packs.get(base, DEFAULT)


def keyboard_of_language(language: str) -> str:
    """That of the computers that show the language, else its own region's, else that of the computers that show its
    interface locale, else American."""
    table = computers()
    for display, keyboard in table:
        if display == language:
            return keyboard
    parts = language.split("-")
    if len(parts) > 1 and re.fullmatch("[A-Z]{2}", parts[1]):
        return language
    interface = interface_locale(language)
    return next((keyboard for display, keyboard in table if interface_locale(display) == interface), DEFAULT)
