"""What the check of early input takes for right."""

from __future__ import annotations

import input_early as early

SEEN = [["mousedown", True, 1600.0], ["mouseup", True, 1670.0], ["click", True, 1670.0], ["wheel", True, 1700.0],
        ["keydown", True, 1710.0]]
LATE = {"seen": SEEN, "paint": 1580.0, "problem": None}
NEVER = {"seen": [], "paint": None, "problem": "timeout"}


def failed(late: dict, never: dict) -> list[str]:
    return [name for name, passed in early.checks(late, never).items() if not passed]


def test_input_that_waited_passes():
    assert failed(LATE, NEVER) == []


def test_a_lost_press_and_one_ahead_of_the_paint_are_named():
    assert failed({**LATE, "seen": SEEN[3:]}, NEVER) == ["input before the first paint arrives, in its order"]
    assert failed({**LATE, "paint": 1650.0}, NEVER) == ["and not ahead of the paint"]


def test_a_page_that_draws_nothing_must_say_so():
    assert failed(LATE, {**NEVER, "problem": None}) == ["input for a page that draws nothing is an error"]
