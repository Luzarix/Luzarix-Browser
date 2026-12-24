"""What a page sees of the focus while something of the browser is open in front of it (WU-B4-02).

Pass: for the context menu, a list, a date picker, suggestions, an extension's popup, a permission question, a script's
dialog and the find bar the page of an offscreen window gets the events of a visible Chrome, in its order, and the same
`document.hasFocus()`, `document.activeElement`, `:focus-visible` and `document.visibilityState` meanwhile.

The expected values are those of Chrome for Testing (`focus_reference.json`). `--visible` measures them again: the
program runs with its windows on the caller's desktop, which must be a hidden one, and gets window messages
(`visible_window.py`); after a new milestone a run of the new Chrome says whether they still hold.

Usage: python engine/build/focus_check.py --out <folder> [--exe <chrome.exe>] [--visible] [--scenario <name> ...]
"""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
import time
from pathlib import Path

import common
import focus_page as page
from engine_session import Pages, Session
from lbc_host import Host, Route
from menus_extension import write_extension
from tracer_check import MODEL
from visible_window import VisibleChrome

PROFILE = "00000000-0000-4000-8000-00000000b424"
SETTLE_SECONDS, STEP_SECONDS, EXTENSION_SECONDS = 1.5, 1.2, 30
REFERENCE = Path(__file__).with_name("focus_reference.json")
REFERENCE_ARGS = ["--no-sandbox", "--disable-field-trial-config", "--window-size=1200,900", "--window-position=20,20",
                  "--disable-features=CalculateNativeWinOcclusion"]

ESCAPE = ("key", "Escape")
# Each scenario: what opens the thing, what closes it. A text field has the focus before.
SCENARIOS = {
    "context menu": ([("click", page.EMPTY, "right")], [ESCAPE]),
    "context menu, a press beside": ([("click", page.EMPTY, "right")], [("click", page.BESIDE)]),
    "list": ([("click", page.LIST)], [ESCAPE]),
    "list, a choice": ([("click", page.LIST), ("key", "ArrowDown")], [("key", "Enter")]),
    "date picker": ([("click", page.PICK)], [ESCAPE]),
    "suggestions": ([("click", page.FIELD), ("key", "ArrowDown")], [ESCAPE]),
    "extension popup": ([("click", page.ADDED), ("shown",)], [ESCAPE]),
    "extension popup, a press beside": ([("click", page.ADDED), ("shown",)], [("click", page.BESIDE)]),
    "permission": ([("click", page.PLACE)], [("answer",)]),
    "alert": ([("click", page.ALERT)], [("answer",)]),
    "find bar": ([("find",)], [ESCAPE]),
    "window of the page": ([("click", page.WINDOW)], [("pause",)]),
}


class Stage:
    """A page and what it reported; the browser it is in says how input gets there."""

    def __init__(self, pages: Pages):
        self.pages = pages

    def said(self, what: str) -> int:
        return sum(1 for r in self.pages.reports if r["type"] == "said" and r["target"] == what)

    def wait(self, true) -> bool:
        end = time.monotonic() + EXTENSION_SECONDS
        while not true() and time.monotonic() < end:
            time.sleep(0.1)
        return true()

    def play(self, steps: list[tuple]) -> dict:
        """Makes the steps; the page's story meanwhile, its state and the active window after them."""
        first, shown = len(self.pages.reports), self.said("shown")
        for name, *parameters in steps:
            if name == "shown":
                self.wait(lambda: self.said("shown") > shown)
            else:
                getattr(self, name)(*parameters)
            time.sleep(STEP_SECONDS)
        reports = self.pages.reports[first:]
        return {"story": page.story(reports), "state": page.state_of(page.newest(self.pages.reports)),
                "active window": self.active()}

    def pause(self) -> None:
        time.sleep(STEP_SECONDS)

    def reset(self) -> None:
        self.click(page.TEXT)
        time.sleep(STEP_SECONDS)


class Visible(Stage):
    def __init__(self, pages: Pages, session: Session):
        super().__init__(pages)
        self.window = VisibleChrome(session.pids())
        toolbar, left, top = map(int, pages.reports[0]["target"].split(","))
        frame = (self.window.main.rect[2] - self.window.main.rect[0] - 1200) // 2
        self.window.move_page(left + frame, top + toolbar)
        self.click, self.key, self.find, self.active = (self.window.click, self.window.key, self.window.find,
                                                        self.window.active)

    def answer(self) -> None:
        self.window.key("Escape")


class Offscreen(Stage):
    def __init__(self, pages: Pages, host: Host, page_id: str):
        super().__init__(pages)
        self.host, self.page_id = host, page_id

    def ask(self, method: str, **params):
        return self.host.call(method, {"profile": PROFILE, "page": self.page_id, **params}, timeout=30)

    def active(self) -> None:
        return None

    def click(self, at: tuple[int, int], button: str = "left") -> None:
        self.ask("input.mouse", event={"action": "click", "x": at[0], "y": at[1], "button": button, "click_count": 1})

    def key(self, code: str, *modifiers: str) -> None:
        self.ask("input.key", event={"action": "press", "code": code, "modifiers": list(modifiers)})

    def find(self) -> None:
        self.key("KeyF", "control")

    def answer(self) -> None:
        self.ask("dialogs.answer", accept=False)


def measure(stage: Stage, names: list[str]) -> dict:
    # A value the field suggests afterwards.
    stage.click(page.FIELD)
    time.sleep(STEP_SECONDS)
    for code in ("KeyL", "KeyU", "KeyX", "Enter"):
        stage.key(code)
        time.sleep(0.1)
    time.sleep(SETTLE_SECONDS)
    seen = {}
    for name in names:
        opened, closed = SCENARIOS[name]
        stage.reset()
        seen[name] = {"open": stage.play(opened), "close": stage.play(closed)}
    return seen


def failures(seen: dict, reference: dict) -> list[str]:
    """The parts of a scenario in which the page saw something else than in the reference."""
    found = []
    for name, parts in seen.items():
        for part, measured in parts.items():
            for what in ("story", "state"):
                expected = reference[name][part][what]
                if measured[what] != expected:
                    found.append(f"{name}, {part}: the {what} is {measured[what]}, not {expected}")
    return found


def run_visible(exe: Path, pages: Pages, names: list[str]) -> dict:
    added = write_extension(Path(tempfile.mkdtemp(prefix="lb-focus-")) / "extension")
    session = Session(exe, [*REFERENCE_ARGS, f"--load-extension={added}"])
    try:
        session.start(pages.url("/"))
        pages.wait(1, 60)
        time.sleep(SETTLE_SECONDS * 2)
        stage = Visible(pages, session)
        stage.wait(lambda: stage.said("ready"))
        return measure(stage, names)
    finally:
        session.stop()


def run_offscreen(exe: Path, pages: Pages, names: list[str]) -> dict:
    folder = Path(tempfile.mkdtemp(prefix="lb-focus-"))
    added = write_extension(folder.with_name(f"{folder.name}-extension"))
    route = Route()
    host = Host(exe, folder, ["--luzarix-window=offscreen", f"--load-extension={added}"], route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        host.open(PROFILE, model, host.profile_dir, [pages.url("/")], restore_session=False)
        opened = host.wait_event("page.created", 30)["page"]["id"]
        pages.wait(1, 30)
        time.sleep(SETTLE_SECONDS)
        stage = Offscreen(pages, host, opened)
        stage.wait(lambda: stage.said("ready"))
        return measure(stage, names)
    finally:
        host.stop()
        route.close()


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--visible", action="store_true", help="measure a visible Chrome (on a hidden desktop)")
    parser.add_argument("--scenario", action="append", choices=list(SCENARIOS))
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    pages = Pages({"/": page.PAGE, "/small": b"<!doctype html><title>small</title>small"})
    run = run_visible if args.visible else run_offscreen
    try:
        seen = run(args.exe or common.dev_exe(), pages, args.scenario or list(SCENARIOS))
    finally:
        (args.out / "reports.json").write_text(json.dumps(pages.reports, indent=1), encoding="utf-8")
        pages.close()
    (args.out / "focus.json").write_text(json.dumps(seen, indent=1), encoding="utf-8")
    wrong = failures(seen, json.loads(REFERENCE.read_text(encoding="utf-8")))
    print("\n".join(["FAIL", *wrong]) if wrong else f"PASS: {len(seen)} scenarios as in Chrome")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
