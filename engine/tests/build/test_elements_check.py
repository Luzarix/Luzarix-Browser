"""Pure parts of the check of single elements (WU-B5-03, WU-B5-04)."""

from __future__ import annotations

import copy

import elements_check
from elements_check import OPTIONS, PLACES

SEEN = {
    "places": {
        "press": {**{name: {"x": (box[0] + box[2]) / 2, "y": (box[1] + box[3]) / 2} for name, box in PLACES.items()},
                  "under": None, "far": None, "deep": None, "colour": {"x": 310, "y": 150}},
        "scroller": {"free": None, "deep": {"x": 300, "y": 20, "width": 185, "height": 100}},
        "occluded": True, "options": OPTIONS,
        "events": [["click", "half", True], ["click", "link", True]], "by ref": "free", "root": True,
        "no such node": "not_found", "at point": ["free", "cover", "inner"], "outside": {}},
    "files": {"no dialog": {"answered": False}, "open dialog": {"answered": True}, "chosen": ["one.txt", "two.txt"],
              "change": ["change", "file", True], "heard below it": ["blur"], "heard": ["blur", "focus", "change"],
              "picker": ["AbortError", True, "blur", "focus"]},
}


def test_what_the_engine_should_answer_passes():
    assert elements_check.failures(SEEN) == []


def test_each_wrong_answer_is_named():
    seen = copy.deepcopy(SEEN)
    seen["places"]["press"]["half"] = {"x": 60, "y": 160}
    seen["places"]["press"]["under"] = {"x": 60, "y": 100}
    seen["files"]["chosen"] = []
    seen["files"]["picker"] = ["AbortError", False]
    assert elements_check.failures(seen) == [
        "half: pressed at {'x': 60, 'y': 160}, not in (150, 140, 220, 180)",
        "under: a place to press {'x': 60, 'y': 100}",
        "the page reads the files", "a picker nobody answers is closed as by a person"]
