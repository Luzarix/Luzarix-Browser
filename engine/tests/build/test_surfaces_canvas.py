"""The canvas check: what differs between two drawings of one scene is compared with Chrome's own differences."""

from __future__ import annotations

import pytest

import surfaces_canvas
from surfaces_values import Checks

SCENE = {"sha": "a", "pixels": b"\0" * 16, "png_equals_pixels": True, "region_differs": set(), "painted": 0,
         "encodings_agree": True}


@pytest.mark.parametrize("mine, same_text, passes", [
    ({1, 2}, True, True),           # a part of Chrome's
    ({1, 9}, True, False),          # another pixel than any of Chrome's
    ({1, 2, 8, 9}, False, True),    # letters drawn with another smoothing: other pixels, about as many
    (set(range(50)), False, False),   # far more than Chrome's
])
def test_a_repeated_drawing_differs_as_in_chrome(monkeypatch, mine, same_text, passes):
    views = {"stock": {1, 2, 3}, "mine": mine}
    monkeypatch.setattr(surfaces_canvas, "canvas_view", lambda run: {
        ("main", "element"): {**SCENE, "repeat_differs": views[run["name"]]}} if "name" in run else {})
    checks = Checks()
    surfaces_canvas.check_canvas(checks, {"name": "stock"}, {"name": "mine"}, {"name": "mine"}, same_text=same_text)
    judged = [item for item in checks.items if "repeat_differs" in item["check"]]
    assert [item["ok"] for item in judged] == [passes]
