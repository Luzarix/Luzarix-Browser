"""What a page learns of a shown window that is not in front (docs/reference/control.md, "Attention").

A program works on a page while its owner has other windows over it: the page must find itself where a page is that
somebody works on, or its first press tells it apart. A person in the same window sees Chrome as it is.

Pass (`attention_rules.py`): whatever is over the window and also when it is minimised, a page a program works on has
the focus, is visible, drawn and in its place, and gets each press as from a person; the other program keeps the
activation. After a person's press the page learns what the desktop has, and a program that comes back brings the
window into sight first and gives it the focus before it presses.

Usage: python engine/build/attention_check.py --out <folder> [--exe <chrome.exe>] [--reference] [--on-desktop]
`--reference`: a genuine Chrome, where a person comes back to the window before the press; nothing is judged. The
windows appear on the caller's desktop: on a computer somebody uses run it on a hidden one. `--on-desktop`: the desktop
is the one in front; only there Chrome notices that a window is covered.
"""

from __future__ import annotations

import argparse
import ctypes
import json
import sys
import time
from functools import partial
from pathlib import Path

import attention_page as page
import attention_rules as rules
import common
from engine_session import Pages, Session
from lbc_host import Host, Route
from other_program import OtherProgram
from visible_window import VisibleChrome
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000a77e"
REFERENCE_ARGS = ["--no-sandbox", "--disable-field-trial-config", "--window-size=1200,800", "--window-position=20,20"]
SW_MINIMIZE, SW_RESTORE = 6, 9
# Chrome looks at what covers a window about once a second.
AWAY_SECONDS, ACT_SECONDS = 2.5, 1
user32 = ctypes.windll.user32


class Desk:
    """The browser's window among others, and what the page said at each step."""

    def __init__(self, pages: Pages, window: VisibleChrome, other: OtherProgram):
        self.pages, self.window, self.other = pages, window, other
        self.steps: dict[str, dict] = {}

    def step(self, name: str, act, seconds: float) -> None:
        since = time.time()
        said = act()
        time.sleep(seconds)
        until = time.time()
        reports = list(self.pages.reports)
        self.steps[name] = {"story": page.story(reports, since, until), "state": page.state_at(reports, until),
                            "front": self.in_front(), **({"said": said} if isinstance(said, str) else {})}

    def in_front(self) -> str:
        front = user32.GetForegroundWindow()
        return "browser" if front == self.window.main.hwnd else "none" if not front else "another"

    def person_presses(self) -> None:
        """A person comes back: the window is shown, nothing is over it, a press."""
        if user32.IsIconic(self.window.main.hwnd):
            user32.ShowWindow(self.window.main.hwnd, SW_RESTORE)
            time.sleep(0.4)
        self.window.click(page.EMPTY)

    def leaves(self, how: str) -> str | None:
        """The window gets out of the way of what the person does."""
        if how == "minimised":
            user32.ShowWindow(self.window.main.hwnd, SW_MINIMIZE)
            return None
        return self.other.ask({"not active": "beside", "covered": "cover"}[how], self.window.main.hwnd)


def place_of_page(pages: Pages, window: VisibleChrome) -> None:
    """Where the viewport begins on the screen, by what the page tells of its window."""
    said = pages.reports[-1]
    wide, high, inner_wide, inner_high = said["size"]
    frame = (wide - inner_wide) // 2
    window.move_page(said["at"][0] + frame, said["at"][1] + high - inner_high - frame)


def play(desk: Desk, program, ways: list[str]) -> None:
    """`program` presses and types through the API; None in the reference."""
    desk.step(rules.START, lambda: None, 1)
    if program:
        for how in ways:
            desk.step(rules.LEFT.format(how=how), partial(desk.leaves, how), AWAY_SECONDS)
            desk.step(rules.ACTS.format(how=how), program, ACT_SECONDS)
        desk.step(rules.PASSES, partial(desk.window.pass_over, page.EMPTY), ACT_SECONDS)
        desk.other.ask("away")
    for how in ways:
        desk.step(rules.PERSON.format(how=how), desk.person_presses, ACT_SECONDS)
        desk.step(rules.LEFT_BY_PERSON.format(how=how), partial(desk.leaves, how), AWAY_SECONDS)
        if program:
            desk.step(rules.COMES.format(how=how), program, ACT_SECONDS)
        desk.other.ask("away")
        desk.step(rules.PERSON_COMES.format(how=how), desk.person_presses, ACT_SECONDS)


def run_engine(exe: Path, pages: Pages, ways: list[str]) -> dict:
    route, other = Route(), OtherProgram()
    host = Host(exe, work_folder("lb-attention-"), ["--luzarix-window=visible"], route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        host.open(PROFILE, model, host.profile_dir, [pages.url("/")], restore_session=False,
                  settings={"window_mode": "visible"})
        opened = host.wait_event("page.created", 30)["page"]["id"]
        pages.wait(3, 30)
        window = VisibleChrome({host.hello["pid"]})
        place_of_page(pages, window)

        def program() -> None:
            asked = {"profile": PROFILE, "page": opened}
            at = {"x": page.TEXT[0], "y": page.TEXT[1]}
            host.call("input.mouse", {**asked, "event": {"action": "click", **at, "button": "left",
                                                         "click_count": 1}}, timeout=15)
            host.call("input.key", {**asked, "event": {"action": "press", "code": "KeyA"}}, timeout=15)

        desk = Desk(pages, window, other)
        play(desk, program, ways)
        return desk.steps
    finally:
        other.close()
        host.stop()
        route.close()


def run_reference(exe: Path, pages: Pages, ways: list[str]) -> dict:
    session, other = Session(exe, REFERENCE_ARGS), OtherProgram()
    try:
        session.start(pages.url("/"))
        pages.wait(3, 60)
        window = VisibleChrome(session.pids())
        place_of_page(pages, window)
        desk = Desk(pages, window, other)
        play(desk, None, ways)
        return desk.steps
    finally:
        other.close()
        session.stop()


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--reference", action="store_true", help="measure a genuine Chrome (on a hidden desktop)")
    parser.add_argument("--on-desktop", action="store_true", help="the desktop is the one in front, nobody uses it")
    parser.add_argument("--way", action="append", choices=rules.WAYS)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    pages = Pages({"/": page.PAGE})
    run = run_reference if args.reference else run_engine
    try:
        seen = run(args.exe or common.dev_exe(), pages, args.way or list(rules.WAYS))
    finally:
        (args.out / "reports.json").write_text(json.dumps(pages.reports), encoding="utf-8")
        pages.close()
    (args.out / "attention.json").write_text(json.dumps(seen, indent=1), encoding="utf-8")
    for name, step in seen.items():
        print(f"\n{name}: {step['state']} front={step['front']} {step.get('said', '')}")
        print("\n".join(map(page.line, step["story"])))
    if args.reference:
        return 0
    wrong = rules.problems(seen, args.way or list(rules.WAYS), args.on_desktop)
    print("\n" + ("\n".join(f"FAIL {each}" for each in wrong) or "ok  the page is where somebody works on it"))
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
