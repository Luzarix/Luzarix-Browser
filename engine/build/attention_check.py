"""What a page learns of a shown window that is not in front (docs/reference/control.md, "Attention").

A program works on a page while its owner has other windows over it: the page must find itself where a page is that
somebody works on, or its first press tells it apart. A person in the same window sees Chrome as it is.

Pass (`attention_rules.py`): whatever is over the window and also when it is minimised, a page a program works on has
the focus, is visible, drawn and in its place, and gets each press as from a person; the other program keeps the
activation, and no list or menu opens over it. After a person's press the page learns what the desktop has, and a
program that comes back brings the window into sight first and gives it the focus before it presses.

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
from engine_session import Pages, Session, top_level_windows
from lbc_host import Host, Route
from other_program import OtherProgram
from visible_window import VisibleChrome
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000a77e"
REFERENCE_ARGS = ["--no-sandbox", "--disable-field-trial-config", "--window-size=1200,800", "--window-position=20,20"]
SW_MINIMIZE, SW_RESTORE = 6, 9
# Chrome looks at what covers a window about once a second.
AWAY_SECONDS, ACT_SECONDS, OPEN_SECONDS = 2.5, 1, 0.8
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
        self.steps[name] = {"since": since, "until": time.time(),
                            "front": self.in_front(), "over": self.seen_over_the_other(),
                            "open": sum(w.visible for w in top_level_windows(self.window.pids)),
                            **({"said": said} if isinstance(said, str) else {})}

    def told(self) -> dict[str, dict]:
        """The steps with what the page said: only now, as a report may come late on a busy computer."""
        time.sleep(1)
        reports = list(self.pages.reports)
        return {name: {**step, "story": page.story(reports, step["since"], step["until"]),
                       "state": page.state_at(reports, step["until"])} for name, step in self.steps.items()}

    def seen_over_the_other(self) -> list[str]:
        """The browser's windows over what the user has in front."""
        return [f"{w.class_name} {w.rect}" for w in self.other.windows_over(self.window.pids)]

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


class Program:
    """What presses and types through the API."""

    def __init__(self, host: Host, opened: str):
        self.host, self.asked = host, {"profile": PROFILE, "page": opened}

    def click(self, at: tuple[int, int], button: str = "left") -> None:
        event = {"action": "click", "x": at[0], "y": at[1], "button": button, "click_count": 1}
        self.host.call("input.mouse", {**self.asked, "event": event}, timeout=15)

    def key(self, code: str) -> None:
        self.host.call("input.key", {**self.asked, "event": {"action": "press", "code": code}}, timeout=15)

    def press_and_type(self) -> None:
        self.click(page.TEXT)
        self.key("KeyA")

    def open_list(self) -> None:
        self.click(page.LIST)

    def open_menu(self) -> None:
        self.click(page.EMPTY, "right")

    def go_to(self, address: str) -> None:
        self.host.call("pages.navigate", {**self.asked, "url": address, "wait": "load"}, timeout=15)

    def take_the_screen(self) -> None:
        """And gives it back with the second press."""
        self.click(page.WIDE)


def play(desk: Desk, program: Program | None, ways: list[str]) -> None:
    """Without a program: the reference."""
    desk.step(rules.START, lambda: None, 1)
    if program:
        for how in ways:
            desk.step(rules.LEFT.format(how=how), partial(desk.leaves, how), AWAY_SECONDS)
            desk.step(rules.ACTS.format(how=how), program.press_and_type, ACT_SECONDS)
            for name, opens in ((rules.LIST, program.open_list), (rules.MENU, program.open_menu)):
                desk.step(name.format(how=how), opens, OPEN_SECONDS)
                program.key("Escape")
            for name in (rules.WHOLE, rules.NORMAL):
                desk.step(name.format(how=how), program.take_the_screen, ACT_SECONDS)
        desk.step(rules.PASSES, partial(desk.window.pass_over, page.EMPTY), ACT_SECONDS)
        desk.other.ask("away")
    for how in ways:
        desk.step(rules.PERSON.format(how=how), desk.person_presses, ACT_SECONDS)
        desk.step(rules.LEFT_BY_PERSON.format(how=how), partial(desk.leaves, how), AWAY_SECONDS)
        if program:
            desk.step(rules.COMES.format(how=how), program.press_and_type, ACT_SECONDS)
        desk.other.ask("away")
        desk.step(rules.PERSON_COMES.format(how=how), desk.person_presses, ACT_SECONDS)
    if program:
        desk.step(rules.STILL, partial(program.go_to, desk.pages.url("/still")), AWAY_SECONDS)
        desk.step(rules.STILL_AWAY, partial(desk.leaves, "minimised"), 2 * AWAY_SECONDS)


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
        desk = Desk(pages, window, other)
        play(desk, Program(host, opened), ways)
        return desk.told()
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
        return desk.told()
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
    pages = Pages({"/": page.PAGE, "/still": page.STILL})
    run = run_reference if args.reference else run_engine
    try:
        seen = run(args.exe or common.dev_exe(), pages, args.way or list(rules.WAYS))
    finally:
        (args.out / "reports.json").write_text(json.dumps(pages.reports), encoding="utf-8")
        pages.close()
    (args.out / "attention.json").write_text(json.dumps(seen, indent=1), encoding="utf-8")
    for name, step in seen.items():
        print(f"\n{name}: {step['state']} front={step['front']} over={step['over']} {step.get('said', '')}")
        print("\n".join(map(page.line, step["story"])))
    if args.reference:
        return 0
    wrong = rules.problems(seen, args.way or list(rules.WAYS), args.on_desktop)
    print("\n" + ("\n".join(f"FAIL {each}" for each in wrong) or "ok  the page is where somebody works on it"))
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
