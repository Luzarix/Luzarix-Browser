"""Input methods in `input_check.py`: the steps of a Japanese word and a Korean syllable as the service sends them, a
character of a second keyboard layout, and what a page sees of them in Chrome on Windows (`ui::TSFTextStore`): a key
while there is a composition comes as "Process", one the method does not keep comes a second time as itself; but
Chrome drops a release of Return whose press the method took (`RenderWidgetHostViewEventHandler::OnKeyEvent`)."""

from __future__ import annotations


def key(action: str, code: str, value: str, **ime) -> tuple[str, dict]:
    """One half of a key stroke; `ime` is what the method makes of it, `kept=True` a release that stays its own."""
    kept = ime.pop("kept", False)
    event = {"action": action, "code": code, "key": value}
    if ime or kept:
        event["ime"] = ime
    return "input.key", {"event": event}


STEPS = [
    key("down", "KeyK", "k", composition="ｋ"), key("up", "KeyK", "k", kept=True),
    key("down", "KeyI", "i", composition="き"), key("up", "KeyI", "i", kept=True),
    key("down", "Space", " ", composition="木"), key("up", "Space", " ", kept=True),
    key("down", "Enter", "Enter", commit="木"), key("up", "Enter", "Enter"),
    key("down", "KeyR", "r", composition="ㄱ"), key("up", "KeyR", "r", kept=True),
    key("down", "KeyK", "k", composition="가"), key("up", "KeyK", "k", kept=True),
    key("down", "Space", " ", commit="가", passes=True), key("up", "Space", " "),
    key("press", "Semicolon", "ж"),
]
TYPED = "木가 ж"


def process(kind: str, code: str, composing: bool) -> list:
    return [kind, "Process", code, 229, composing]


# Keys: type, key, code, keyCode, isComposing. Compositions: type, data.
EVENTS = [
    process("keydown", "KeyK", False), ["compositionstart", ""], ["compositionupdate", "ｋ"],
    process("keyup", "KeyK", True),
    process("keydown", "KeyI", True), ["compositionupdate", "き"], process("keyup", "KeyI", True),
    process("keydown", "Space", True), ["compositionupdate", "木"], process("keyup", "Space", True),
    process("keydown", "Enter", True), ["compositionend", "木"],
    process("keyup", "Enter", False),
    process("keydown", "KeyR", False), ["compositionstart", ""], ["compositionupdate", "ㄱ"],
    process("keyup", "KeyR", True),
    process("keydown", "KeyK", True), ["compositionupdate", "가"], process("keyup", "KeyK", True),
    process("keydown", "Space", True), ["compositionend", "가"],
    ["keydown", " ", "Space", 32, False], ["keypress", " ", "Space", 32, False],
    process("keyup", "Space", False), ["keyup", " ", "Space", 32, False],
    ["keydown", "ж", "Semicolon", 186, False], ["keypress", "ж", "Semicolon", 1078, False],
    ["keyup", "ж", "Semicolon", 186, False],
]


def seen(log: list[dict]) -> list[list]:
    """The keys and compositions of the page's log; an update that repeats the text says nothing new."""
    out: list[list] = []
    shown = None
    for event in log:
        if event["type"].startswith("key"):
            out.append([event["type"], event["key"], event["code"], event["keyCode"], event["composing"]])
        elif event["type"].startswith("composition"):
            repeated = event["type"] == "compositionupdate" and event["data"] == shown
            shown = event["data"]
            if not repeated:
                out.append([event["type"], event["data"]])
    return out


def checks(run: dict) -> dict[str, bool]:
    return {"keys of an input method": seen(run["log"]) == EVENTS}
