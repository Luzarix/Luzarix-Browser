"""What the check of input on every kind of page takes for right."""

from __future__ import annotations

import input_pages as kinds

FINE = {"took": 0.2, "problem": None}


def passes(**seen: dict) -> bool:
    return all(kinds.checks(seen).values())


def test_input_that_arrives_at_once_passes():
    assert passes(blank=FINE, picture=FINE)


def test_a_page_that_holds_input_up_fails():
    assert not passes(blank=FINE, picture={"took": 10.0, "problem": None})
    assert not passes(blank={"took": 10.0, "problem": "timeout: the page has drawn nothing yet"})
    assert not passes(blank={"took": None, "problem": "not opened"})
    assert not passes()
