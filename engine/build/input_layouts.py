"""The keyboard layouts `input_check.py` types on: their documents as the service sends them (the device catalogue),
the steps on a French keyboard, and what a page sees there in Chrome on Windows (the messages of a real keyboard:
AltGr comes with the left Control, a dead key types nothing until the next one)."""

from __future__ import annotations

import json

import common

LAYOUTS = common.ENGINE.parent / "service/crates/logic/lb-catalog/data/keyboard_layouts/windows.json"


def key(code: str, *modifiers: str) -> tuple[str, dict]:
    return "input.key", {"event": {"action": "press", "code": code, "modifiers": list(modifiers)}}


def by_value(action: str, value: str, *modifiers: str) -> tuple[str, dict]:
    return "input.key", {"event": {"action": action, "key": value, "modifiers": list(modifiers)}}


def document(keyboard: str) -> dict:
    """The catalogue's record of a keyboard (`keyboard_keys` of the engine model)."""
    records = json.loads(LAYOUTS.read_text(encoding="utf-8"))["records"]
    return next(record for record in records if keyboard in record["locales"])


STEPS_FR = [key("KeyQ"), key("BracketLeft"), key("KeyE"),                               # "a", "ê" with a dead key
            by_value("down", "AltGraph", "alt_graph"), key("Digit0", "alt_graph"), by_value("up", "AltGraph"),
            by_value("press", "1")]
TYPED_FR = "aê@1"
# Type, key, code, keyCode, Control held, AltGr held.
EVENTS_FR = [
    ["keydown", "a", "KeyQ", 65, False, False], ["keypress", "a", "KeyQ", 97, False, False],
    ["keyup", "a", "KeyQ", 65, False, False],
    ["keydown", "Dead", "BracketLeft", 221, False, False], ["keyup", "Dead", "BracketLeft", 221, False, False],
    ["keydown", "e", "KeyE", 69, False, False], ["keypress", "ê", "KeyE", 234, False, False],
    ["keyup", "e", "KeyE", 69, False, False],
    ["keydown", "Control", "ControlLeft", 17, True, False], ["keydown", "AltGraph", "AltRight", 18, False, True],
    ["keydown", "@", "Digit0", 48, False, True], ["keypress", "@", "Digit0", 64, False, True],
    ["keyup", "@", "Digit0", 48, False, True],
    ["keyup", "Control", "ControlLeft", 17, False, True], ["keyup", "AltGraph", "AltRight", 18, False, False],
    ["keydown", "1", "Digit1", 49, False, False], ["keypress", "1", "Digit1", 49, False, False],
    ["keyup", "1", "Digit1", 49, False, False],
]


def french_checks(run: dict) -> dict[str, bool]:
    """The keys of the French keyboard as the page saw them."""
    seen = [[e["type"], e["key"], e["code"], e["keyCode"], e["ctrl"], e["altGraph"]] for e in run["log"]
            if e["type"].startswith("key")]
    return {"keys of a French keyboard": seen == EVENTS_FR}
