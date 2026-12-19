"""Row 13 expectations: client-rect noise off by default, in returned text rectangles only when on."""

from __future__ import annotations

import surfaces_rects as rects


class Checks:
    def __init__(self):
        self.items = []

    def expect(self, name, ok, detail=None):
        self.items.append((name, bool(ok)))


def report(text, box=(10, 30, 100, 20), width=181):
    value = {"text": list(text), "text_again": list(text), "text_rects": [list(text)], "range": list(text),
             "range_rects": [list(text)], "box": list(box), "layout": {"offset_width": width, "fit_width": "181.2px"}}
    return {"reports": {"main": {"results": {"client_rects": value}}}}


def test_switch_turns_the_noise_on():
    model = {"noise": {"client_rects": False}}
    assert rects.with_client_rects(model)["noise"]["client_rects"] is True
    assert model["noise"]["client_rects"] is False


def test_checks_pass_for_moved_text_and_fixed_boxes():
    stock = report((10, 10, 181.21875, 19.5))
    checks = Checks()
    rects.check_client_rects(checks, stock, stock, report((10, 10, 181.25, 19.53125)))
    assert checks.items and all(ok for _, ok in checks.items)


def test_checks_fail_when_layout_or_boxes_move():
    stock = report((10, 10, 181.21875, 19.5))
    checks = Checks()
    rects.check_client_rects(checks, stock, stock, report((10, 10, 181.25, 19.5), box=(10, 30, 100.03, 20), width=182))
    assert [name for name, ok in checks.items if not ok] == [
        "client rects main: whole-pixel boxes and layout stay"]
