"""Pure parts of the check of whole-page and marked pictures (WU-B5-05)."""

from __future__ import annotations

import copy

import pictures_check as check

RED, BLUE = [198, 40, 40], [21, 101, 192]
SEEN = {
    "whole": {"said": [1500, 5000], "size": [1500, 5000], "wanted": [1500, 5000], "seen": [], "scroll": check.SCROLL,
              "colours": [check.TOP, check.FRAME, check.END, check.WHITE]},
    "marked": {"said": [1500, 700], "size": [1500, 700], "wanted": [1500, 700],
               "colours": [RED, BLUE, RED, check.TOP, check.TOP]},
    "behind": ["webp", 1500, 5000],
}


def test_whole_and_marked_pictures_pass():
    assert check.failures(SEEN) == []


def test_each_fault_is_named():
    seen = copy.deepcopy(SEEN)
    seen["whole"]["colours"][3] = [0, 0, 0]
    seen["whole"]["seen"] = ["resize"]
    seen["marked"]["colours"][1] = check.TOP
    seen["behind"] = ["webp", 1500, 700]
    assert check.failures(seen) == [
        "top, frame of another site, end and white", "the page noticed nothing", "a tab in the background",
        "a frame at each mark"]


def test_the_page_is_plain_html():
    assert b"{{" not in check.PAGE and b"}}" not in check.PAGE
