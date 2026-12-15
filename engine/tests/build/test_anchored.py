"""Anchored edits: unique anchors, the include edit, the diff against the state before Luzarix."""

from __future__ import annotations

import anchored
import common
import pytest


def test_an_anchor_found_twice_or_not_at_all_stops_the_patch():
    with pytest.raises(SystemExit, match="found 2 times"):
        anchored.edited("a.cc", "x\nx\n", [("x\n", "y\n")])
    with pytest.raises(SystemExit, match="found 0 times"):
        anchored.edited("a.cc", "x\n", [("z\n", "y\n")])


def test_the_include_edit_adds_a_separate_block_after_the_own_header():
    anchor, replacement = anchored.include_after("a/b.h", "luzarix/c.h")
    assert anchor == '#include "a/b.h"\n'
    assert replacement == '#include "a/b.h"\n\n#include "luzarix/c.h"  // Luzarix\n'


def test_the_patch_is_the_diff_against_the_pristine_copy(tmp_path):
    layout = common.Layout(tmp_path, "1.0")
    (layout.src / "d").mkdir(parents=True)
    (layout.src / "d" / "f.cc").write_bytes(b"one\ntwo\nthree\n")
    (layout.state / "pristine" / "d").mkdir(parents=True)
    (layout.state / "pristine" / "d" / "f.cc").write_bytes(b"one\ntwo\n")
    text = anchored.make_patch(layout, {"d/f.cc": [("two\n", "two\nadded\n")]})
    assert text.startswith("diff --git a/d/f.cc b/d/f.cc\n--- a/d/f.cc\n+++ b/d/f.cc\n")
    assert "+added\n" in text and "three" not in text
