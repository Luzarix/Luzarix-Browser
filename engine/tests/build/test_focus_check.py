"""The check of the focus behind popups: its reference is complete, and each difference from it is named."""

import copy
import json

import focus_check as check
import focus_page as page

REFERENCE = json.loads(check.REFERENCE.read_text(encoding="utf-8"))


def report(n: int, event: str, target: str | None, focus: bool = True) -> dict:
    return {"n": n, "type": event, "target": target, "focus": focus, "active": "text", "ring": None,
            "shown": "visible"}


def test_every_scenario_has_its_reference():
    assert list(REFERENCE) == list(check.SCENARIOS)
    for parts in REFERENCE.values():
        assert set(parts) == {"open", "close"}


def test_chrome_has_no_differences_from_itself():
    assert check.failures(REFERENCE, REFERENCE) == []


def test_a_page_that_keeps_its_focus_behind_a_popup_is_named():
    seen = {"extension popup": copy.deepcopy(REFERENCE["extension popup"])}
    seen["extension popup"]["open"]["story"] = seen["extension popup"]["open"]["story"][:-2]
    seen["extension popup"]["open"]["state"]["focus"] = True
    found = check.failures(seen, REFERENCE)
    assert [line.split(" is ")[0] for line in found] == [
        "extension popup, open: the story", "extension popup, open: the state"]


def test_a_story_tells_what_changed():
    # As they arrive: requests may overtake each other.
    reports = [report(2, "blur", "window", focus=False), report(1, "blur", "text"), report(3, "said", "open")]
    assert page.story(reports) == ["blur text", "blur window [focus=False]"]


def test_the_newest_report_is_of_the_open_document():
    before, loaded, after = report(40, "click", "field"), report(1, "loaded", "95,10,10"), report(2, "focus", "text")
    assert page.newest([before, loaded, after]) is after
