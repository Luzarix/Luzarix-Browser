"""Pure parts of the check of `tracer.watch` (WU-B5-03)."""

from __future__ import annotations

import watch_check

SEEN = {"at rest": [], "dom": [3], "style": [4], "scroll": [5, 6], "frame": [7], "storm": [8, 9, 10, 11],
        "new document": [12], "closed": [], "closed twice": "not_found"}


def test_what_the_engine_should_tell_passes():
    assert watch_check.failures(SEEN) == []


def test_each_wrong_answer_is_named():
    seen = {**SEEN, "at rest": [2], "frame": [], "storm": list(range(8, 60)), "new document": [60], "closed": [61]}
    assert watch_check.failures(seen) == [
        "a change is told: frame", "a page at rest is silent", "many changes are told together",
        "a closed watch is silent"]
