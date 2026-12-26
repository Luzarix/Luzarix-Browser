"""unseen_check.py: windows that end as by a person pass; one that stays, appears or tells of the owner does not."""

import copy

import unseen_check as check

SEEN = {step: {"end": end[0] if isinstance(end, tuple) else end, "heard": heard, "took": 2500, "focus": True,
               "shown": []}
        for step, (end, heard) in check.EXPECTED.items()}
SEEN["notification"] = {"end": [1, 0], "heard": [], "took": 3000, "focus": True, "shown": []}
SEEN["schemes"] = {"end": [False, True], "heard": check.AWAY, "took": 90, "focus": True, "shown": []}
SEEN["person"] = {"end": ["active", "unlocked"], "heard": [], "took": 900, "focus": True, "shown": []}


def test_windows_closed_by_a_person_pass():
    assert check.failures(SEEN) == []


def test_each_fault_is_named():
    seen = copy.deepcopy(SEEN)
    seen["print"] = {"end": "nothing within 20 s", "shown": []}
    seen["share"]["shown"] = [{"class_name": "ShareSheet"}]
    seen["screen"]["took"] = 20
    seen["schemes"]["end"] = [True, False]
    seen["notification"]["end"] = [0, 0]
    seen["person"]["end"] = ["idle", "locked"]
    assert check.failures(seen) == [
        "print: ended with nothing within 20 s, heard None", "print: closed after None ms", "screen: closed after 20 ms",
        "share: a window on the desktop", "print: the page stays without the focus",
        "schemes: Google Chrome's and Chromium's opened [True, False]",
        "notification: there and closed [0, 0]", "person: ['idle', 'locked']"]


def test_a_network_without_screens_passes():
    assert check.failures({**SEEN, "cast": {**SEEN["cast"], "end": "NotFoundError"}}) == []


def test_every_step_is_expected_or_judged_by_itself():
    assert set(check.STEPS) == {*check.EXPECTED, *check.ASKED, "schemes"}
