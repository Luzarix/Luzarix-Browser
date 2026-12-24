"""Pure parts of the check of drags, touch and pen (WU-B4-06)."""

from __future__ import annotations

import copy

import drag_check


def event(kind: str, target: str = "zone", **more) -> dict:
    return {"kind": kind, "target": target, "trusted": True, "off": [8, 90], **more}


DROP = ["dropped", {"text": "card 1", "types": ["text/plain"], "files": []}]
FILES = ["dropped", {"text": "", "types": ["Files"], "files": [["dropped.txt", "from a file"]]}]
SEEN = {
    "element": {"log": [event("mousemove", "card"), event("dragstart", "card"), event("dragenter"), event("dragover"),
                        event("drop"), event("dragend", "card", effect="move")], "told": [DROP]},
    "rest": {"log": [event("dragover")] * 18, "told": [DROP]},
    "after": {"log": [event("mousemove", buttons=0)], "told": []},
    "frame": {"log": [event("dragend", "card", effect="none")], "told": []},
    "frame files": {"log": [], "told": [["frame dropped", FILES[1]]]},
    "escape": {"log": [event("dragstart", "card"), event("dragend", "card", effect="none")], "told": []},
    "selection": "some words", "busy": "conflict",
    "files": {"log": [event("dragenter"), event("drop")], "told": [FILES]},
    "tap": {"log": [event("pointerdown", "tap", pointer="touch"), event("click", "tap")], "told": []},
    "pen": {"log": [event("pointerdown", "tap", pointer="pen", pressure=0.5, tilt=20)], "told": []},
    "scrolled": 290,
}


def test_what_a_page_should_see_passes():
    assert drag_check.failures(SEEN) == []


def test_each_wrong_answer_is_named():
    seen = copy.deepcopy(SEEN)
    seen["element"]["log"][-1] = event("dragend", "card", effect="none", off=[-300, 12])
    seen["element"]["log"].append(event("mouseup"))
    seen["rest"]["log"] = seen["rest"]["log"][:3]
    seen["files"]["told"] = []
    seen["scrolled"] = 0
    assert drag_check.failures(seen) == [
        "the source learns what was done", "the screen points are the pointer's", "no click after a drop",
        "a resting pointer is told", "files are read by the page", "a finger scrolls"]


def test_the_way_ends_at_the_target():
    points = [(event["x"], event["y"]) for _, event in drag_check.way((0, 0), (100, 50), 40)]
    assert points[0] == (10, 5) and points[-1] == (100, 50)
