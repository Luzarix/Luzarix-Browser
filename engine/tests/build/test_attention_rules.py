"""The verdict of `attention_check.py` on the stories of a page."""

from __future__ import annotations

import copy

import attention_rules as rules

HERE = {"focus": True, "shown": "visible", "fps": 60, "tick": 4.6, "at": [20, 20], "size": [1200, 800, 1184, 700]}
WHOLE = {**HERE, "at": [0, 0], "size": [1920, 1080, 1920, 1080]}
AWAY = {**HERE, "focus": False, "shown": "hidden"}


def event(ms: int, kind: str, focus: bool = True, shown: str = "visible") -> dict:
    return {"ms": ms, "type": kind, "focus": focus, "shown": shown, "trusted": True}


def presses(after: int = 20) -> list[dict]:
    return [event(after + 5 * turn, kind) for turn, kind in enumerate(rules.PRESSES)]


def step(story: list[dict], state: dict = HERE, front: str = "another", windows: int = 1) -> dict:
    return {"story": story, "state": dict(state), "front": front, "over": [], "open": windows}


def as_it_should_be() -> dict[str, dict]:
    how = "minimised"
    back = [event(5, "visibilitychange", focus=False), event(6, "focus"), *presses(500)]
    return {rules.START: step([]), rules.PASSES: step([]), rules.STILL: step([]), rules.STILL_AWAY: step([]),
            rules.LEFT.format(how=how): step([]), rules.ACTS.format(how=how): step(presses()),
            rules.LIST.format(how=how): step([], windows=2), rules.MENU.format(how=how): step([], windows=2),
            rules.WHOLE.format(how=how): step([], WHOLE), rules.NORMAL.format(how=how): step([]),
            rules.PERSON.format(how=how): step(presses()),
            rules.LEFT_BY_PERSON.format(how=how): step([event(5, "blur", focus=False)], AWAY),
            rules.COMES.format(how=how): step(back), rules.PERSON_COMES.format(how=how): step(presses())}


def wrong(name: str, change) -> list[str]:
    steps = copy.deepcopy(as_it_should_be())
    change(steps[name.format(how="minimised")])
    return rules.problems(steps, ["minimised"], on_desktop=False)


def test_a_page_where_somebody_works_passes():
    assert rules.problems(as_it_should_be(), ["minimised"], on_desktop=False) == []


def test_a_page_that_learns_of_the_other_program_fails():
    assert wrong(rules.LEFT, lambda step: step["story"].append(event(9, "blur", focus=False)))
    assert wrong(rules.LEFT, lambda step: step["state"].update(shown="hidden"))
    assert wrong(rules.LEFT, lambda step: step["state"].update(fps=0))
    assert wrong(rules.STILL_AWAY, lambda step: step["state"].update(tick=15.6))


def test_a_press_that_does_not_arrive_or_finds_no_focus_fails():
    assert wrong(rules.ACTS, lambda step: step["story"].clear())
    assert wrong(rules.ACTS, lambda step: step["story"][0].update(focus=False))


def test_a_page_that_does_not_get_the_whole_screen_or_not_back_fails():
    assert wrong(rules.WHOLE, lambda step: step.update(state=HERE))
    assert wrong(rules.WHOLE, lambda step: step["over"].append("Chrome_WidgetWin_1"))
    assert wrong(rules.NORMAL, lambda step: step["state"].update(size=[160, 28, 1184, 700]))


def test_a_list_over_the_other_program_or_none_fails():
    assert wrong(rules.LIST, lambda step: step["over"].append("Chrome_WidgetWin_2"))
    assert wrong(rules.MENU, lambda step: step.update(open=1))


def test_a_second_pointer_fails():
    assert wrong(rules.PASSES, lambda step: step["story"].append(event(9, "pointermove")))


def test_a_program_that_takes_the_window_in_front_fails():
    assert wrong(rules.ACTS, lambda step: step.update(front="browser"))


def test_a_press_right_after_the_window_came_fails():
    assert wrong(rules.COMES, lambda step: step.update(story=[event(5, "visibilitychange"), event(6, "focus"),
                                                              *presses(40)]))


def test_a_focus_after_the_press_fails():
    assert wrong(rules.COMES, lambda step: step.update(story=[event(5, "visibilitychange"), *presses(500),
                                                              event(700, "focus")]))


def test_a_person_sees_chrome_as_it_is():
    assert wrong(rules.LEFT_BY_PERSON, lambda step: step.update(state=HERE))
