"""Pure parts of the page methods check (WU-B4-08)."""

from __future__ import annotations

import copy

import pages_check
from pages_check import COLOUR, WAITS

SEEN = {
    "navigation": {"waits": {wait: ["/first", 200] for wait in WAITS}, "back": "/first", "forward": "/second",
                   "no later entry": "invalid_state", "reloads": 1, "slow load": "timeout",
                   "failed load": "navigation_failed", "a download": "navigation_failed"},
    "keyboard": {"focus": True, "keys": 1},
    "tabs": {"opened": ["third", False], "background picture": COLOUR, "events": True, "listed": True,
             "activated": True, "active one": True, "left": True, "closed page": "not_found"},
    "window": {"width": 900, "height": 700, "inner_width": 884, "inner_height": 580},
    "page sees": [900, 700, 884, 580],
    "density": 1.25,
    "pictures": {"size": [1105, 725], "colour": COLOUR, "clip size": [125, 62], "clip colour": COLOUR,
                 "files": {"png": True, "jpeg": True, "webp": True}, "clip outside": "invalid_params"},
    "pdf": {"inline": True, "file": True},
}


def test_what_the_engine_should_answer_passes():
    assert pages_check.failures(SEEN) == []


def test_each_wrong_answer_is_named():
    seen = copy.deepcopy(SEEN)
    seen["navigation"]["slow load"] = None
    seen["page sees"] = [1920, 1040, 1904, 920]
    seen["pictures"]["colour"] = [0, 0, 0]
    assert pages_check.failures(seen) == [
        "navigation, slow load: None instead of 'timeout'",
        "pictures, colour: [0, 0, 0] instead of [10, 120, 200]",
        "window: the page sees [1920, 1040, 1904, 920], the engine says [900, 700, 884, 580]"]


def test_the_pixel_reader_is_one_expression():
    source = pages_check.PIXEL.format(data="AAAA")
    assert "{{" not in source and 'atob("AAAA")' in source
