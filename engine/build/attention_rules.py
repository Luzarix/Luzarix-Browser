"""What `attention_check.py` expects of the page at each step; genuine Chrome's order of events with a person who comes
back to a window (`--reference`, 159.0.8154.113) is the model: visible, the focus, then the press."""

from __future__ import annotations

WAYS = ("not active", "covered", "minimised")
STILL, STILL_AWAY = "a page that stands still", "the same page minimised"
START, PASSES = "start", "the computer's mouse passes over the window"
# The steps for each way a window gets out of sight: before a person has pressed anything in it, and after.
LEFT, ACTS = "{how}", "{how}: a program acts"
LIST, MENU = "{how}: a program opens a list", "{how}: a program opens a menu"
WHOLE, NORMAL = "{how}: the page takes the whole screen", "{how}: the page gives the screen back"
PERSON, LEFT_BY_PERSON = "before {how}: a person presses", "{how} after a person"
COMES, PERSON_COMES = "{how} after a person: a program acts", "{how}: a person comes back"

PRESSES = ["pointerdown", "mousedown", "click", "keydown"]
CHANGES = ("focus", "blur", "visibilitychange", "state", "freeze", "resume")
# A person who brought a window back looks at it before the press.
LOOK_MS = 400
# The share of the first pace a page is still drawn at behind another window.
PACE = 1 / 3
# Windows gives a program out of sight the timers of a sleeping computer: 16 ms where a page asks for 4.
TICKS = 2


def _presses_arrive(step: dict) -> list[str]:
    presses = [event for event in step["story"] if event["type"] in PRESSES]
    if [event["type"] for event in presses] != PRESSES:
        return [f"the presses came as {[event['type'] for event in presses]}"]
    return [f"{event['type']} found the page without the focus, not visible or as a script's"
            for event in presses if not (event["focus"] and event["shown"] == "visible" and event["trusted"])]


def _nothing_changes(step: dict, start: dict) -> list[str]:
    """The page learns nothing: it is where it was and goes on."""
    state, first = step["state"], start["state"]
    wrong = [f"{event['type']} after {event['ms']} ms" for event in step["story"] if event["type"] in CHANGES]
    wrong += [f"{name} is {state[name]}, was {first[name]}" for name in ("focus", "shown", "at", "size")
              if state[name] != first[name]]
    if state["fps"] < first["fps"] * PACE:
        wrong.append(f"drawn {state['fps']} times a second, was {first['fps']}")
    return wrong


def _desktop_is_told(step: dict, hidden: bool) -> list[str]:
    """A person left the window: the page knows as much as in Chrome."""
    state = step["state"]
    wrong = ["the page kept the focus"] if state["focus"] else []
    if hidden != (state["shown"] == "hidden"):
        wrong.append(f"the page is {state['shown']}")
    return wrong


def _comes_back(step: dict, hidden: bool) -> list[str]:
    """In sight, the focus, the press; a window that was out of sight is looked at first."""
    came = {}
    for event in step["story"]:
        came.setdefault(event["type"], event["ms"])
    expected = [*(["visibilitychange"] if hidden else []), "focus", "pointerdown"]
    if missing := [name for name in expected if name not in came]:
        return [f"no {' and no '.join(missing)}"]
    order = [name for name in came if name in expected]   # as they came first
    wrong = [] if order == expected else [f"the order is {order}"]
    if hidden and came["pointerdown"] - came["visibilitychange"] < LOOK_MS:
        wrong.append(f"pressed {came['pointerdown'] - came['visibilitychange']} ms after the window came")
    return wrong


def _opens_unseen(step: dict, before: dict) -> list[str]:
    """It is there, and nothing of the browser is over what the user has in front."""
    wrong = [f"over the other program: {window}" for window in step["over"]]
    if step["open"] <= before["open"]:
        wrong.append("nothing opened")
    return wrong


def _over_the_screen(step: dict, start: dict) -> list[str]:
    """The page has the whole screen of the window, which stays where it is among the others."""
    wrong = [f"over the other program: {window}" for window in step["over"]]
    outer, inner = step["state"]["size"][:2], step["state"]["size"][2:]
    if outer != inner or inner[1] <= start["state"]["size"][3]:
        wrong.append(f"the window is {outer}, the page {inner}")
    if not step["state"]["focus"] or step["state"]["shown"] != "visible":
        wrong.append("the page is out of sight")
    return wrong


def problems(steps: dict[str, dict], ways: list[str], on_desktop: bool) -> list[str]:
    """`on_desktop`: Chrome notices there that another window covers the browser's."""
    found, start = [], steps[START]

    def judge(name: str, how: str, wrong: list[str]) -> None:
        found.extend(f"{name.format(how=how)}: {each}" for each in wrong)

    if not (start["state"]["focus"] and start["state"]["shown"] == "visible"):
        found.append(f"start: {start['state']}")
    found += [f"{PASSES}: {event['type']}" for event in steps[PASSES]["story"]]
    exact, away = (steps[name]["state"]["tick"] for name in (STILL, STILL_AWAY))
    if away > exact * TICKS:
        found.append(f"{STILL_AWAY}: a timer of 4 ms takes {away} ms, was {exact}")
    for how in ways:
        hidden = how == "minimised" or (how == "covered" and on_desktop)
        judge(LEFT, how, _nothing_changes(steps[LEFT.format(how=how)], start))
        acts = steps[ACTS.format(how=how)]
        judge(ACTS, how, _presses_arrive(acts) + _nothing_changes(acts, start))
        for name in (LIST, MENU):
            judge(name, how, _opens_unseen(steps[name.format(how=how)], acts))
        judge(WHOLE, how, _over_the_screen(steps[WHOLE.format(how=how)], start))
        normal = {**steps[NORMAL.format(how=how)], "story": []}
        judge(NORMAL, how, _nothing_changes(normal, start))
        judge(PERSON, how, _in_front(steps[PERSON.format(how=how)]))
        judge(LEFT_BY_PERSON, how, _desktop_is_told(steps[LEFT_BY_PERSON.format(how=how)], hidden))
        comes = steps[COMES.format(how=how)]
        judge(COMES, how, _presses_arrive(comes) + _comes_back(comes, hidden))
        judge(PERSON_COMES, how, _in_front(steps[PERSON_COMES.format(how=how)]))
        for left, acting in ((LEFT, ACTS), (LEFT_BY_PERSON, COMES)):
            before, after = (steps[name.format(how=how)]["front"] for name in (left, acting))
            if after != before:
                judge(acting, how, [f"the window in front was {before}, is {after}"])
    return found


def _in_front(step: dict) -> list[str]:
    press = [event for event in step["story"] if event["type"] == "pointerdown"]
    if not press:
        return ["the press did not arrive"]
    return [] if press[0]["focus"] and press[0]["shown"] == "visible" else ["the press found the page not in front"]
